//! **`expect_absent` passes on "names nothing" alone** — M94/T94.11
//! (R-h-agent-1, `docs/results-review-282f4ac4.md`).
//!
//! `TestApp::expect_absent` counted any error from `ui.resolve` as
//! absence, so an AMBIGUOUS answer (the selector matched two nodes) and an
//! INVALID_PARAMS one (the selector does not parse) both passed: a test
//! asserting that a control is gone passed with the control present twice,
//! or with the selector mistyped. Ported from the review's probe
//! (`target/review-probes/agent-reload-macros/harness`): a tree with
//! `#save` on two nodes and `#head` on one.
//!
//! Both directions: an absent id and an absent text pass; a duplicated id,
//! a duplicated text, two malformed selectors and an id present once
//! fail, each failure naming what the agent answered.

use fulgurite::event::{Event, InputQueue};
use fulgurite::{pass, Constraints, NodeState, StaticTree, Style, Widget};
use fulgurite_agent::harness::TestApp;
use fulgurite_agent::{AgentHost, TreeRef};
use fulgurite_widgets::ops::{Button, Label};

#[derive(StaticTree, Default)]
#[widget(row)]
struct Pair {
    #[widget_id("save")]
    save: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
    a: Pair,
    b: Pair,
}

#[derive(Default)]
struct App {
    ui: Ui,
}

impl fulgurite::event::App for App {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Self, m: Self::Msg) -> bool {
        match m {}
    }
    type Tree = Ui;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 200.0 };

struct Host {
    app: App,
    states: [NodeState; Ui::NODE_COUNT],
    styles: Vec<Style>,
    input: fulgurite::event::InputState,
    queue: InputQueue<64>,
    frame: u64,
}

impl AgentHost for Host {
    fn input_capacity(&self) -> usize {
        self.queue.capacity()
    }
    fn tree(&self) -> TreeRef<'_> {
        TreeRef::of_root(&self.app.ui, &self.styles, &self.states)
    }
    fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
        let mut tree = fulgurite_agent::TreeMut::of_root(&mut self.app.ui, &self.styles, &self.states, None);
        agent.frame_done(&mut tree, Default::default());
        true
    }
    fn enqueue(&mut self, ev: Event) {
        self.queue.push(ev);
    }
    fn pump(&mut self) -> (u64, bool) {
        let mut handled = false;
        while let Some(ev) = self.queue.pop() {
            handled |= pass::dispatch(&mut self.app, &self.styles, &mut self.states, &mut self.input, &ev);
        }
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, VIEW);
        self.frame += 1;
        (self.frame, handled)
    }
}

fn host() -> Host {
    let mut app = App::default();
    app.ui.head.set("title");
    app.ui.a.save.label = "save";
    app.ui.b.save.label = "save";
    let styles = pass::default_styles(&app.ui);
    let mut h = Host { app, states: [NodeState::default(); Ui::NODE_COUNT], styles, input: Default::default(), queue: InputQueue::new(), frame: 0 };
    pass::layout(&mut h.app.ui, &h.styles, &mut h.states, VIEW);
    h
}

#[test]
fn expect_absent_passes_only_on_a_selector_that_names_nothing() {
    let mut h = host();
    let mut t = TestApp::new(&mut h);
    // (selector, what it is, whether expect_absent must pass, a word the
    // failure must name)
    let cases: [(&str, &str, bool, &str); 7] = [
        ("#nope", "an id no node carries", true, ""),
        (r#"~"no such text""#, "a text no node shows, quoted (M95/T95.18)", true, ""),
        ("#save", "an id on two nodes", false, "-32002"),
        ("~save", "a text on two nodes", false, "-32002"),
        ("#head >", "malformed: a step with no right side", false, "-32602"),
        ("%x", "malformed: a key that is not a number", false, "-32602"),
        ("#head", "an id present once", false, "resolved"),
    ];
    let mut wrong = 0;
    for (sel, what, pass, names) in cases {
        let r = t.expect_absent(sel);
        let why = r.as_ref().err().map(|e| format!("{}: {}", e.what, e.why.lines().next().unwrap_or(""))).unwrap_or_default();
        let ok = r.is_ok() == pass && (pass || why.contains(names));
        println!(
            "expect_absent({sel:?}) [{what}] -> {} (want {}{}){}",
            if r.is_ok() { "Ok".to_owned() } else { format!("Err({why})") },
            if pass { "Ok" } else { "Err" },
            if pass { String::new() } else { format!(", naming {names:?}") },
            if ok { "" } else { "  WRONG" }
        );
        wrong += !ok as usize;
    }
    println!("wrong {wrong} / {} (bound 0)", cases.len());
    assert_eq!(wrong, 0, "{wrong} expect_absent answers differ from the table");
}
