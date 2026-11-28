//! M64/T64.0: `--bin paint_sink`'s forwarder forwards every `Painter`
//! method (`docs/plan-lss-parity.md` §1.5 item 24), held to the check
//! `Deferring` is held to (`crates/fulgurite/tests/support/every_command.rs`).
//!
//! Both of the bench's stacks are checked: three `Fwd<dyn Painter>`
//! layers, which is what the bench's "three dyn wrappers" row paints
//! through, and three statically composed ones.

use benches::fwd::Fwd;
use fulgurite::display::{DisplayList, Painter};

#[path = "../../crates/fulgurite/tests/support/every_command.rs"]
mod every_command;

#[test]
fn the_bench_forwarder_forwards_every_command() {
    let mut direct = DisplayList::new();
    every_command::paint(&mut direct);

    let mut wrapped = DisplayList::new();
    {
        let mut a = Fwd::<dyn Painter>(&mut wrapped);
        let mut b = Fwd::<dyn Painter>(&mut a);
        let mut c = Fwd::<dyn Painter>(&mut b);
        every_command::paint(&mut c);
    }
    every_command::assert_forwards("three dyn Fwd", &direct, &wrapped);

    let mut composed = DisplayList::new();
    {
        let mut a = Fwd(&mut composed);
        let mut b = Fwd(&mut a);
        let mut c = Fwd(&mut b);
        every_command::paint(&mut c);
    }
    every_command::assert_forwards("three static Fwd", &direct, &composed);
}

/// What a command stream cannot show: the surface bounds, a deferral and
/// the arena origin each reach the leaf through the forwarder.
#[test]
fn the_bench_forwarder_forwards_every_query() {
    let bounds = Some([0.0, 0.0, 800.0, 600.0]);
    let mut leaf = every_command::Surfaced::new(bounds);
    {
        let mut f = Fwd::<dyn Painter>(&mut leaf);
        assert_eq!(f.clip_bounds(), bounds, "Fwd hid the surface bounds");
        f.in_arena(Some((7, 3)));
        assert!(f.defer(9, 40), "Fwd refused a deferral its leaf takes");
        f.in_arena(None);
    }
    println!("deferred {:?}, arenas {:?}", leaf.deferred, leaf.arenas);
    assert_eq!(leaf.deferred, [(9, 40)], "the deferral did not reach the leaf, or lost its fade");
    assert_eq!(leaf.arenas, [Some((7, 3)), None], "the arena origin did not reach the leaf");
}

/// The shader bracket, where the core's `shader` feature is on in this
/// graph (`benches/build.rs`): a forwarder that inherited it would turn
/// the bracket into a plain clip on itself.
#[cfg(fulgurite_shader)]
#[test]
fn the_bench_forwarder_forwards_the_shader_bracket() {
    let paint = |p: &mut dyn Painter| {
        p.shader([0.0, 0.0, 10.0, 10.0], fulgurite::display::ShaderId(2), &[1, 2, 3, 4]);
        p.rect([1.0, 1.0, 2.0, 2.0], fulgurite::display::Color(1, 2, 3, 255));
        p.shader_end();
    };
    let mut direct = DisplayList::new();
    paint(&mut direct);
    let mut wrapped = DisplayList::new();
    paint(&mut Fwd::<dyn Painter>(&mut wrapped));
    let kinds = |l: &DisplayList| l.cmds.iter().map(every_command::kind).collect::<Vec<_>>();
    println!("shader bracket: {:?} -> {:?}", kinds(&direct), kinds(&wrapped));
    assert_eq!(kinds(&direct), kinds(&wrapped), "Fwd rewrote the shader bracket");
    assert!(direct.cmds == wrapped.cmds, "Fwd changed the shader bracket's commands");
}
