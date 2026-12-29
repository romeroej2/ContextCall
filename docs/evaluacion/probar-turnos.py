"""Run isolated production InterviewTracker logic on synthetic finalized turns. Requires rustc."""
from pathlib import Path
import subprocess, sys, csv
import tempfile

here = Path(__file__).resolve().parent
rust_path = 'crates/contextcall-core/src/intelligence/interview_engine.rs'
before = '--before' in sys.argv
src = (subprocess.check_output(['git','show','ba6e345:'+rust_path], cwd=here, text=True)
       if before else (here.parents[1]/rust_path).read_text())
cases = (here/'casos.tsv').read_text()
if '--voice' in sys.argv:
    cases = 'group\ttarget\ttext\n'
    for lang in ['es','en']:
        phase = 'antes' if before else 'despues'
        with open(here/f'voz-{lang}-{phase}.csv') as audio:
            rows = [r for r in csv.DictReader(audio) if r['pista'] == lang]
        assert len(rows)==48
        for i,r in enumerate(rows):
            target = int(i % 12 in (0,1,2,3,7,11))
            cases += f"{lang}-{r['modelo']}\t{target}\t{r['texto']}\n"
if '--extra' in sys.argv:
    cases = (here/'adicionales.tsv').read_text()
# Only replace the external Speaker type. Preserve thresholds, classification and tracker state.
constants = src[src.index('const MAX_PENDING_QUESTION_CHARS'):src.index('const MAX_RESUME_BYTES')]
start = src.rindex('#[derive', 0, src.index('pub enum QuestionSignal'))
end = src.rindex('#[derive', 0, src.index('pub enum GateOutput'))
if '--holdout' in sys.argv:
    cases = (here/'reserva.tsv').read_text()
driver = """
pub enum Speaker { You, Them }
fn main() {
    println!("grupo,objetivo,detectado,resultado,texto");
    for row in include_str!("casos.tsv").lines().skip(1) {
        let mut fields = row.split('\\t');
        let group = fields.next().unwrap();
        let target = fields.next().unwrap();
        let turns = fields.next().unwrap();
        let mut tracker = InterviewTracker::new();
        let mut hits = vec![];
        for (index, part) in turns.split('|').enumerate() {
            let (speaker, text) = match part.strip_prefix("YO:") {
                Some(s) => (Speaker::You, s),
                None => (Speaker::Them, part)
            };
            if tracker.on_utterance(&speaker, text).is_some() {
                hits.push((index+1).to_string());
            }
        }
        let actual = if hits.is_empty() { "0".to_string() } else { hits.join("+") };
        let result = if actual == target { "OK" } else { "REVISAR" };
        println!("{group},{target},{actual},{result},{}", turns.replace(',', "，"));
    }
}
"""
with tempfile.TemporaryDirectory() as d:
    path = Path(d)
    (path/'casos.tsv').write_text(cases)
    if not before:
        # A forced cut is annotated by | between consecutive remote fragments.
        driver = driver.replace('tracker.on_utterance(&speaker, text)', '''
            tracker.on_segment(&speaker, text,
                !part.starts_with("YO:") &&
                turns.split('|').nth(index+1).is_some_and(|next| !next.starts_with("YO:")))''')
    (path/'test.rs').write_text(constants + src[start:end] + driver)
    subprocess.run(['rustc', '--edition=2021', 'test.rs'], cwd=d, check=True)
    subprocess.run([path/'test'], check=True)
