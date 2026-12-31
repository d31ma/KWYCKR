use serde_json::{Value, json};
use yckr_core::node_driver::NodeDriver;

struct LateWorkDriver;

impl LateWorkDriver {
    const EVENTS: &'static str = include_str!("application-events.js");
    const PAGE: &'static str = r"
const timers = [], intervals = []
globalThis.setTimeout = (work, delay) => { timers.push({ work, delay }); return timers.length }
globalThis.clearTimeout = (id) => { if (timers[id - 1]) timers[id - 1].cleared = true }
globalThis.setInterval = (work) => { intervals.push(work); return intervals.length }
globalThis.clearInterval = () => {}
const turn = async () => { for (let count = 0; count < 20; count += 1) await null }
const passLimit = async () => {
  for (const timer of timers.filter((item) => item.delay === 10000 && !item.cleared)) { timer.cleared = true; timer.work() }
  await turn()
}
const start = async (metadata) => {
  const work = Promise.withResolvers()
  const seen = { drawn: 0, failed: 0 }
  const bus = new TacApplicationEvents({ changed: () => { seen.drawn += 1 }, failed: () => { seen.failed += 1 } })
  const owner = { slow: () => work.promise, tick() {} }
  bus.attach(owner, metadata, {})
  const started = bus.initialize(owner).then(() => 'kept', () => 'removed')
  await turn()
  return { bus, owner, work, seen, started }
}
const listens = { listeners: [{ method: 'slow', event: 'Asked' }] }
const asked = async () => { const page = await start(listens); page.bus.publish('Asked', 1); await turn(); return page }
const steps = async (page, ...actions) => {
  const states = []
  for (const action of actions) { await action(page); await turn(); states.push([page.seen.drawn, page.seen.failed]) }
  return states
}
const finish = (page) => page.work.resolve()
const refuse = (page) => page.work.reject(new Error('refused'))
const leave = (page) => page.bus.dispose(page.owner)
";
    const WORK: &'static str = r"
const report = {
  finishedLate: await steps(await asked(), passLimit, finish),
  refusedLate: await steps(await asked(), passLimit, refuse),
  leftEarly: await steps(await asked(), passLimit, leave, finish),
  finishedInTime: await steps(await asked(), finish, passLimit),
  refusedInTime: await steps(await asked(), refuse, passLimit),
}
const repeated = await start({ timers: [{ method: 'slow', every: 1000 }] })
void intervals.at(-1)()
await turn()
report.repeatedLate = await steps(repeated, passLimit, finish)
report.closedLate = await steps(await start({ pre_destroy: 'slow' }), leave, passLimit, finish)
console.log(JSON.stringify(report))
";
    const START: &'static str = r"
const slowStart = { post_construct: 'slow', timers: [{ method: 'tick', every: 1000 }] }
const opened = async (...actions) => {
  const earlier = intervals.length
  const page = await start(slowStart)
  const states = await steps(page, ...actions)
  return { start: await page.started, states, timers: intervals.length - earlier }
}
console.log(JSON.stringify({
  waiting: await opened(passLimit),
  finishedLate: await opened(passLimit, finish),
  refusedLate: await opened(passLimit, refuse),
  leftLate: await opened(passLimit, leave, finish),
  finishedInTime: await opened(finish, passLimit),
  refusedInTime: await opened(refuse, passLimit),
}))
";

    fn run(steps: &str) -> Value {
        let source = format!("{}{}{steps}", Self::EVENTS, Self::PAGE);
        let mut command = NodeDriver::command();
        command.args(["--input-type=module", "--eval", &source]);
        let output = NodeDriver::output(&mut command).expect("node harness");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_str(stdout.trim()).expect("results")
    }
}

#[test]
fn work_that_ends_after_the_limit_draws_the_page_again_while_its_owner_exists() {
    if !NodeDriver::available() {
        eprintln!("skipping: node is unavailable");
        return;
    }
    assert_eq!(
        LateWorkDriver::run(LateWorkDriver::WORK),
        json!({
            "finishedLate": [[0, 1], [1, 1]],
            "refusedLate": [[0, 1], [1, 1]],
            "leftEarly": [[0, 1], [0, 1], [0, 1]],
            "finishedInTime": [[1, 0], [1, 0]],
            "refusedInTime": [[0, 1], [0, 1]],
            "repeatedLate": [[0, 1], [1, 1]],
            "closedLate": [[0, 0], [0, 1], [0, 1]],
        })
    );
}

#[test]
fn a_start_that_passes_the_limit_keeps_the_component_and_draws_it_when_the_work_ends() {
    if !NodeDriver::available() {
        eprintln!("skipping: node is unavailable");
        return;
    }
    assert_eq!(
        LateWorkDriver::run(LateWorkDriver::START),
        json!({
            "waiting": { "start": "kept", "states": [[0, 1]], "timers": 0 },
            "finishedLate": { "start": "kept", "states": [[0, 1], [1, 1]], "timers": 1 },
            "refusedLate": { "start": "kept", "states": [[0, 1], [1, 1]], "timers": 0 },
            "leftLate": { "start": "kept", "states": [[0, 1], [0, 1], [0, 1]], "timers": 0 },
            "finishedInTime": { "start": "kept", "states": [[0, 0], [0, 0]], "timers": 1 },
            "refusedInTime": { "start": "removed", "states": [[0, 0], [0, 0]], "timers": 0 },
        })
    );
}
