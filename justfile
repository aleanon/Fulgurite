default:
    @just --list

# Everyday commands.
#
#   just test   -- the every-commit gate. Deterministic, no numbers, no
#                  network. Everything here either passes or names a file
#                  and a line.
#   just check  -- before calling work done. Slower: `test`, the cross,
#                  GPU, SIMD, thread and book builds, and `live` -- every
#                  live gate, which needs a display and FAILS without one
#                  unless FULGURITE_ALLOW_SKIP=1 (a skip is not a pass).
#   just ci     -- the executed gate (M43/T43.13): `check`'s closure step by
#                  step, plus the ci-only steps, against a COMMIT in a clean
#                  worktree, with a record `just ci-verify` reads.
#   just ci-fast -- tier 1, what .github/workflows/ci.yml runs on a hosted
#                  runner (no remote yet, so it has not run there).
#   manual      -- bench, firewall. Machine-dependent; never gates a commit.
#                  Time them under `just bench-lock`.

# ---------------------------------------------------------------------------
# The gate
# ---------------------------------------------------------------------------

# The every-commit gate.
test: static selftest release-shape dev-shape fixtures observe-inlining firmware

# Static checks first: sub-second, no compile. A dead doc reference should
# not cost a 30-second build to discover.

# Static drift checks: no compile, sub-second.
static:
    ./scripts/check_no_unsafe.sh        # M0: no `unsafe` anywhere in crates/*/src
    ./scripts/check_doc_identifiers.sh  # backticked names in comments must exist in code
    ./scripts/check_derive_attrs.sh     # every derive helper attribute must have a user
    ./scripts/check_doc_paths.sh        # cited docs/*.md and bench binaries must exist
    ./scripts/check_docs_index.sh       # M91/T91.56: docs/README.md indexes every docs/*.md, and links none that is gone
    ./scripts/check_book_includes.sh    # book includes, anchors and links must all resolve
    ./scripts/check_attr_table.sh       # the attribute table in lib.rs and the book must agree
    ./scripts/check_book_tiers.sh       # M94/T94.23: the book's tier block and table say what the core's manifest says
    ./scripts/check_default_features_doc.sh # M95/T95.19: a crate doc's "The default features are ..." is its manifest's default
    ./scripts/check_derive_errors.sh    # M55: every derive error sentence is pinned by a .stderr
    python3 scripts/check_derive_attr_cases.py # M97/T97.22: every attribute every derive declares has an unknown-key, a duplicate and an empty compile-fail case, and one for each position its derive does not read (M98/T98.22)
    ./scripts/check_lss_coverage.sh     # M61/T61.5: every .lss is read both ways by some test
    ./scripts/check_one_agent_server.sh # M39: one agent transport; nothing else binds a listener
    ./scripts/check_locks.sh            # both Cargo.lock files match their manifests (--locked)
    ./scripts/check_toolchain_targets.sh  # every --target used is declared in rust-toolchain.toml
    ./scripts/check_ci_claims.sh        # no bare dependency/[[bin]] count in the justfile or ci.yml
    ./scripts/check_drive_coverage.sh   # M42: every exported widget is driven, or owed with an owner
    ./scripts/check_idle_citations.sh   # M47: a comment citing idle numbers cites a file that has them
    ./scripts/check_agent_env.sh        # M48/T48.11: FULGURITE_AGENT_ADDR is read by the window alone
    ./scripts/check_agent_methods.sh    # M48/T48.14: the skill and the book name exactly the methods the code answers
    python3 scripts/ui_check.py selftest # M48/T48.3: an unmeasured app.perf is NOT MEASURED, not a pass
    python3 scripts/agent_client.py selftest # M48/T48.13: quit raises on an error reply
    ./scripts/check_observe.sh          # every widget publishes itself to a reader, or says why not
    ./scripts/check_fitted_tables.sh    # M92/T92.99: a padded table is published through `Fitted`, never as the slice cut off its array
    ./scripts/check_extender_surface.sh # M92/T92.94: a widget written outside the framework (fixtures/widget-ext) names no `#[doc(hidden)]` item of the core
    ./scripts/check_on_event_tests.sh   # M57/D2: a direct on_event test goes through the pass or says why not
    ./scripts/check_fill_paint.sh       # M82/T82.3: every border site paints the node's fill first, and declares the bit
    ./scripts/check_shell_headless.sh   # M83/T83.0: the shell names no winit, softbuffer or wgpu (D1 b's premise)
    ./scripts/check_default_crates.sh   # M84/T84.0(c): K2 -- the default window's crates against the merge base with main (M91/T91.53), or the milestone base AGENT.md names when main contains HEAD (M95/T95.12; refuses with none): none added, the count not grown
    ./scripts/check_ci_env.sh           # M95/T95.13: every knob a gate reads with a default is cleared by `just ci` or kept and recorded
    python3 scripts/ci_verify.py --selftest # M96/T96.7: ci-verify refuses a run that refused its skip, did not call itself green, or ran less than the full step set at its commit (canned records both ways)
    python3 scripts/ci_cache.py --selftest # M103/T103.10: every way a cache key goes stale re-runs the step or unit by name, and a docs-only edit reuses what did not read it (canned records)
    python3 scripts/ci_cache.py check-includes # M103/T103.7: no compile-time include names a path the cache's code digest leaves out (docs/, book/, *.md)
    ./scripts/gpu_skip.sh --selftest    # M95/T95.15: a GPU leg skips only when its window said it had no adapter (canned logs both ways); M96/T96.9: and never when its pipeline or surface failed
    ./scripts/check_tray_cost.sh        # M90/T90.7: K90c's crate clause -- tray under a11y's +71, exactly ksni's four over a11y, no tokio
    ./scripts/check_backend_sets.sh     # M92/T92.20, T92.21: an X11-only build lists no Wayland crate (bound 0), a Vulkan-only one no GLES crate; each family's pattern shown matching elsewhere
    python3 scripts/drive/run.py --selftest-scale # M91/T91.59: widget-drive's scale-2 leg refuses a window at another scale
    python3 scripts/drive/run.py --selftest-lint # M102/T102.3: widget-drive judges lint findings by key, not by count
    python3 scripts/check_builds_before_legs.py # M102/T102.13: every live script builds every leg's binary before its first leg
    python3 scripts/check_builds_before_legs.py --selftest # M102/T102.13: the build-order reader, on canned scripts
    ./scripts/gpu_parity.sh --selftest  # M91/T91.59: gpu-parity's legs name their backend; drop20 has a floor
    ./scripts/windows_rss.sh --selftest # M91, R-l-34: windows-rss fails when K89b fires on the GPU share, and when window 2 never presented
    python3 scripts/renderer_seam.py --selftest # M92/T92.46: renderer-seam's drive refuses the framework's canvas, a whole-window redraw and a stale partial frame
    python3 scripts/check_review_ledger.py m91 # M91/T91.0: every 26ff183 review finding is in exactly one ledger row, with a status the rules know
    python3 scripts/check_review_ledger.py m92 # M92/T92.0: the same for the d06e7bec goal review and its plan; the pairs are a table in the script
    python3 scripts/check_review_ledger.py m94 # M94: the same for the 282f4ac4 review and its plan
    python3 scripts/check_review_ledger.py m95 # M95: the same for the 7536906f review (R4) and its plan
    python3 scripts/check_review_ledger.py m96 # M96: the same for the c2108d4e review (R5) and its plan
    python3 scripts/check_review_ledger.py m97 # M97: the same for the a24949d4 review (R6) and its plan
    python3 scripts/check_review_ledger.py m98 # M98: the same for the f0cbf519 review (R7) and its plan
    python3 scripts/check_review_ledger.py m99 # M99: the same for the a78486f0 targeted round (R8) and its plan
    python3 scripts/check_review_ledger.py m100 # M100: the same for the fc924cb5 review (R9) and its plan
    python3 scripts/check_retired_claims.py # M96/T96.18, M97/T97.20: no comment under crates/*/src, examples/ or fixtures/ claims a retired mechanism (arenas styled from a probe or template instance; a GPU image-atlas size limit)
    python3 scripts/check_retired_claims.py --selftest # M99/T99.23: the comment reader finds a phrase in a trailing, block, nested block and doc comment, and not in a string literal
    ./scripts/check_manifests.sh        # M92/T92.97: every library crate's package carries both licence texts, a description, a repository, and a version on each internal dependency
    ./scripts/check_skip_records.sh     # M94/T94.14: FULGURITE_ALLOW_SKIP is read by scripts/requirement.sh alone, which records every skip for `just ci`
    ./scripts/check_filtered_tests.sh   # M94/T94.15: a `cargo test` line that selects by name checks it ran a test (scripts/tests_ran.sh)
    ./scripts/check_static_plants.sh    # M91/T91.53: every check above has a planted self-test, or is a self-test of canned input
    ./scripts/check_static_plants.sh --selftest # M99/R-n-close-1: it follows a dependency spelled on a continued line, accepting a planted check there and refusing an unplanted one by name

# The structural scans, over one parsed index of the source (M98/T98.7,
# docs/plan-review-fixes-f0cbf519.md Q2): `tools/source-index`, a dev tool
# on `syn` that nothing shipping depends on. They compile, so they are not
# in `static`; their plants are the `build` tier's, and
# check_static_plants.sh holds this recipe to them as it does `static`.
# Each scan's header says what the index cannot see (receiver types,
# macro-emitted items, what a call does at run time).
scans:
    cargo test -q -p fulgurite-source-index --test index # M98/T98.7: R7's planted-mutation set is found, and the index's blind spots are reported unseen
    cargo test -q -p fulgurite-source-index --test corpus # M100/T100.11: every scan that reads a role (call, take, literal, region, field) classifies each corpus spelling, instantiated with its own targets, to the exact site count, or names it `// cannot-see:` (both directions); members missed today are KNOWN with the finding that fixes them; the scans are src/scans' modules and every test file calls one
    cargo test -q -p fulgurite-source-index --test catalogue_rows # M98/T98.8: every `impl Node` in fulgurite-widgets has a row in the catalogue's table (a11y_roles.rs ROWS), however it is spelled
    cargo test -q -p fulgurite-source-index --test arena_owners # M98/T98.8: every `arena_mut` owner, however its impl is spelled, has a row in the empty-and-filled sweep (fulgurite-widgets/tests/arena_owners.rs)
    cargo test -q -p fulgurite-source-index --test containers # M98/T98.9: core's hand-written containers have an own-size case, and every type with a widget slot a forwards case (the catalogue's containers are found by the program, a11y_roles.rs)
    cargo test -q -p fulgurite-source-index --test dispatch_answers # M98/T98.10: every dispatch call consumes its answer in a listed shape (a branch, a scrutinee, a binding read later, a #[must_use] return), and nothing outside the pass reads a Consumed set's length as a mark
    cargo test -q -p fulgurite-source-index --test caret_spans # M98/T98.12: every `caret::spans` caller, through renames and in any directory, passes line ends in a shape of correct use, and one outside the catalogue has a case (the behaviour: fulgurite-shell/tests/selection_tint_sweep.rs)
    cargo test -q -p fulgurite-source-index --test pointer_cancel # M96/T96.4, M98/T98.13: every function handed an event whose tokens name `PointerUp` (through renames, macro bodies included) names `PointerCancel` or says why not, and each typed receiver that does has a `// cancel: <Type>` case
    cargo test -q -p fulgurite-source-index --test cache_bounds # M96/T96.11, M98/T98.16: every store a renderer keeps (a field declared, through aliases and wrappers, as a map, a set, a VecDeque, a String, a Vec of buffer owners, or an outside struct holding one) says what bounds its bytes in a `bound:` line
    cargo test -q -p fulgurite-source-index --test frame_take # M96/T96.12, M98/T98.15: a buffer the frame path keeps (a field or `&mut` parameter declared Vec/VecDeque/String, an Option of one, or a struct of them) is not taken by mem::take/replace/swap, Option::take, a collected drain or split_off, or by a workspace callee handed it, unless put back or said why
    cargo test -q -p fulgurite-source-index --test overlay_readers # M96/T96.0, M98/T98.14: every call of an OverlaySink method on a receiver whose sink type is declared is in top_active, the trap routine, the listed overlay machinery (each reason held by a named test) or a function with a `site:` case with a passive overlay open; every asker of top_active has one (the untyped rest: the event matrix's trap pass)
    cargo test -q -p fulgurite-source-index --test hostile_hooks # M98/T98.4 (rule 13): session_guard.rs's hostile widget overrides every method of `trait Node` with `fire(<its name>)`, but the ones `leaf_common!` writes
    cargo test -q -p fulgurite-source-index --test harness_claims # M100/T100.19: every public method of `impl TestApp` has a row in fulgurite-agent/tests/expect_reach.rs's CLAIMS, a claim (run there on a node its scroller clipped and one outside its parent, and held to failing) or the reason it is none
    cargo test -q -p fulgurite-source-index --test line_breaks # M98/T98.6 (rule 13): every literal in the widgets' source that is or holds an ends_line character (the set read from the predicate), in an expression, a pattern or a macro, and every `.lines()`, sits in a function with a `// line-break:` reason
    cargo test -q -p fulgurite-source-index --test methods # M99/T99.6 (R-n-agent-6): every method the agent's routers (handle, handle_input, dispatch_input) and the window's answer_agent answer, by match arm or `method ==`, has a row in fulgurite_agent::METHODS and every row is routed; the window's arms are classed as the window's
    cargo test -q -p fulgurite-source-index --test lss_setters # M61/T61.2, M98/T98.11: every Patch setter, in any `impl Patch` block, has a .lss declaration and every declaration a setter; every mirror! enum matches the core's
    cargo test -q -p fulgurite-source-index --test ident_from_string # M98/T98.23: every `Ident::new` and `format_ident!` in the macros crate says, in an `// ident:` comment, why its string is always an identifier (a raw field's name is not: R-m-agent-reload-macros-2)
    cargo test -q -p fulgurite-source-index --test case_fold # M98/T98.36: every case fold in the widgets (eq_ignore_ascii_case, to_[ascii_]lowercase, to_[ascii_]uppercase) is the shared `same_fold` or has a `// fold:` reason (the behaviour: fulgurite-widgets/tests/choose.rs)
    cargo test -q -p fulgurite-source-index --test diagnostic_lines # M98/T98.34: no print to stdout or stderr in the window crate or the shell's src (profile.rs excluded) outside tests, but the default hook and lines with a `// stderr:` reason (the behaviour: fulgurite-winit's tray unit test, fulgurite-shell/tests/window_diagnostics.rs)
    cargo test -q -p fulgurite-source-index --test retired_claims # M99/T99.23: doc text that is not a comment (`#[doc = ..]`, `#![doc = ..]`, a cfg_attr doc, a concat! of literals) claims no retired mechanism of check_retired_claims.py's table
    cargo test -q -p fulgurite-source-index --test coverage_consumers # M100/T100.24: every call of TextPaint::coverage under crates/*/src, however it is spelled, is in a consumer CONSUMERS names with the hostile test that hands it a short slice (the behaviour: fulgurite-wgpu/tests/hostile_seams.rs, fulgurite-device/tests/parity.rs), and every listed consumer still calls it
    cargo test -q -p fulgurite-source-index --test redraw_reasons # M100/T100.35: every `request_redraw` in the window crate, however it is spelled, is in `Slot::ask_redraw` (the window's own frame, which input reaches through `ask_input_redraw`) or has a `// redraw:` reason naming the platform request it answers (the behaviour: `just a11y-drive`'s `--input` leg)
    cargo test -q -p fulgurite-source-index --test stack_series # M100/T100.18: every hand-written `impl Widget` in the core and the widgets crate whose STACK names another type's STACK has a series! in fixtures/embedded/src/bin/fwq.rs (judged by `just stack`) or a `// stack series:` reason on its impl

# Core with every feature and every target (M102/T102.2, R-g-close-79): a
# test that needs a feature of a dev-dependency, which core's dev edge to
# the widgets never carries (M43/T43.7), belongs in a fixture that states
# it (fixtures/reload-tests, fixtures/observe-tests), or this fails.
core-all-features:
    cargo clippy -q -p fulgurite --all-targets --all-features -- -D warnings

# Default features == the shipped shape. This is the ONLY build that compiles
# what docs/verification-notes.md scopes its argument to; `--workspace` cannot
# produce it, because fulgurite-agent, examples/counter and fixtures/hot-app
# turn on `observe`/`reload` and cargo unifies features across the selection.
# Nor can a plain `-p fulgurite` on its own: a dev-dependency's features
# unify into the crate under test, and until M43/T43.7 core's dev edge asked
# for the widgets' `observe`. scripts/release_shape.sh builds under
# `--cfg fulgurite_release_shape`, where core refuses `observe`/`reload` (the
# tripwire), prints core's resolved features and its test count, and fails
# on zero tests. The `observe` tests live in fixtures/observe-tests, and
# the ones that need `reload` on core and the widgets in fixtures/reload-tests.
#
# The steady-state allocation gate runs with the dev-shape tests, as
# `crates/fulgurite-shell/tests/alloc_gate.rs` — its own binary, since
# #[global_allocator] is per-binary. Every path it draws asserts **zero**,
# not a budget -- truetype text included since M50/T50.2. The one budget is
# the threaded rasteriser's (`just threads`, tests/alloc_gate_threads.rs):
# exactly the spawns, 3 per worker + 1, by decision, because a pool would
# cost more than the frame (docs/results-allocation.md, M50/T50.4).

# Default features: the shipped shape, and the only one docs/verification-notes.md covers.
release-shape: const-budget
    ./scripts/release_shape.sh

# `--exclude fulgurite-wgpu` on all three: the GPU backend is a
# workspace member so it is type-checked and tested, but wgpu is the
# largest dependency tree in the workspace and minutes of compile
# (docs/results-gpu.md §5 counts it, and says how), and this runs on
# every commit. It is built and tested in `check` instead, by the `gpu`
# recipe below. The crate being *in* the workspace is what keeps its
# Cargo.lock shared and its version drift visible; being out of this
# command is what keeps the gate under a minute.

# Dev surface: observe + reload, unified across the workspace by cargo.
dev-shape:
    # Under cargo-nextest, a process per test (docs/results-ci-time.md,
    # "nextest": 36.5 s -> 7.4 s here, the same 1,701 tests), and the
    # doctests, which nextest does not run, beside it -- together the
    # 1,715 `cargo test --workspace` ran. `.config/nextest.toml` kills a
    # test that hangs.
    @command -v cargo-nextest >/dev/null || { echo "dev-shape: FAIL -- cargo-nextest is a prerequisite: cargo binstall cargo-nextest (or cargo install cargo-nextest --locked)" >&2; exit 1; }
    # M91/T91.1: a system-face test fails here rather than skipping; and
    # M94/T94.13 (R-h-gates-1): `agent_transport` fails with no display
    # rather than exiting 0. Under FULGURITE_ALLOW_SKIP=1 `requirement.sh`
    # drops both and records the skip for `just ci` (M94/T94.14).
    FULGURITE_REQUIRE_FONTS=$(./scripts/requirement.sh dev-shape "the system-face tests") FULGURITE_REQUIRE_DISPLAY=$(./scripts/requirement.sh dev-shape "agent_transport's window") cargo nextest run --workspace --exclude fulgurite-wgpu
    cargo test --doc --workspace --exclude fulgurite-wgpu
    # M34/T34.1: the shadow oracle is a feature, so its test needs it on.
    cargo test -p fulgurite-shell --features shadow-oracle --test shadow
    # M96/T96.1: every dispatch path marks its consumer, held by the oracle.
    cargo test -p fulgurite-shell --features shadow-oracle --test consumers_marked
    # M63/T63.2: margin is the core's opt-in `margin` feature, which no
    # workspace crate enables, so its gate and the seed-mask probe run with it
    # here; without it both compile to the plain layout and prove nothing.
    cargo test -p fulgurite --features margin --test margin --test align_self
    # M86/T86.1's blend: `transitions` is enabled by no workspace crate since
    # M64/T64.13 (nothing writes a level), so its gate runs with it here.
    cargo test -p fulgurite --features transitions --test transition_shade
    cargo test -p fulgurite-widgets --features fulgurite/margin --test style_reads
    # M63/T63.4: opacity is the core's opt-in `opacity` feature, which no
    # workspace crate enables either: its gates' "applied" legs run here,
    # and the default `nextest` above runs their "stored, not applied" legs.
    # M64/T64.11: `overflow_clip` again here, because the fade's stamp shares
    # `paint_mix` with the clip bit and must keep it.
    cargo test -p fulgurite --features opacity --test opacity --test overlay --test sheet_lint
    cargo test -p fulgurite-widgets --features fulgurite/opacity --test style_reads
    cargo test -p fulgurite-shell --features fulgurite/opacity --test opacity_paint
    cargo test -p fulgurite-agent --features fulgurite/opacity --test opacity_journal --test overflow_clip
    # M99/T99.0: the damage gate's `margin`, `opacity` and `align-self`
    # steps, which the workspace run above judges exempt, without the
    # features that apply them.
    cargo test -p fulgurite-shell --features agent,fonts,fulgurite/margin,fulgurite/opacity --test damage_covers
    # M91/T91.3: what a relayout between frames hides from the oracle, in
    # three arms, and the ground truth without it.
    cargo test -p fulgurite-shell --features shadow-oracle,agent,fonts --test shadow_masking
    cargo test -p fulgurite-shell --features agent --test shadow_masking
    # M54/T54.1: the screen-reader tree without the agent -- NodeDesc stays
    # 48 B, and the widgets still publish roles, under `a11y` alone.
    cargo test -p fulgurite-widgets --features a11y --test a11y_roles --test desc_size
    # M92/T92.99: no showcase demo shows a control nobody wired. Behind the
    # showcase's `agent`, which is what gives a node its stats, so the
    # workspace run above compiles it out.
    ./scripts/tests_ran.sh cargo test -q -p showcase --features agent no_demo_leaves_a_control_unwired
    # M54/T54.7: a dropped file's translation is behind `dnd`.
    cargo test -p fulgurite-winit --features dnd --test translate
    # M43/T43.9: the golden gates. Both need `fonts` OFF (a golden with
    # system text records the machine's fonts), and `--workspace` turns it
    # on, so above they compile to zero tests (golden.rs) or lose their
    # golden test (failure_screen.rs). Here the shell is built alone.
    cargo test -p fulgurite-shell --test golden --test failure_screen --test fonts_off
    # M55/T55.4 (R12-F5): the window's strategy is a type the application
    # chooses; no feature in the graph changes `Pane<A>`'s. Built with
    # showcase's own `everything` feature on, which used to forward to the
    # window crate and turn `&mut Pane<A> -> &mut Host<A>` into E0308.
    cargo test --workspace --exclude fulgurite-wgpu --features showcase/everything --test inval_param
    # M43/T43.11: text tests shape a committed face; the discovery test
    # must find a system one (not skip) unless FULGURITE_ALLOW_SKIP=1.
    just fonts
    # M50/T50.0: the allocation gate's truetype arms, with the feature named
    # for this binary rather than left to `--workspace`'s unification, and
    # refused at fewer than three -- a feature split must not compile them
    # out while the binary's block-glyph arms keep it green (M43/R17-F1).
    cargo test -q -p fulgurite-shell --features fonts --test alloc_gate
    n=$(cargo test -q -p fulgurite-shell --features fonts --test alloc_gate -- --list 2>/dev/null | grep -c '^truetype::'); echo "alloc_gate: $n truetype arms (bound >= 3)"; [ "$n" -ge 3 ]
    # M83/T83.3: the shader bracket, with the core's and the shell's
    # `shader` named for these binaries rather than left to `--workspace`'s
    # unification (nothing in the default graph turns it on), and the
    # allocation gate's `shader` arm refused at fewer than one.
    cargo test -q -p fulgurite --features shader --test shader_cmd --test glass_cmd
    cargo test -q -p fulgurite-shell --features shader --test shader_software --test contrast_commands --test svg --test clip_test
    cargo test -q -p fulgurite-shell --features fonts,shader --test alloc_gate
    n=$(cargo test -q -p fulgurite-shell --features fonts,shader --test alloc_gate -- --list 2>/dev/null | grep -c '^shader::'); echo "alloc_gate: $n shader arms (bound >= 1)"; [ "$n" -ge 1 ]
    # M83/T83.4: `Program::shaders` reaches `Program::host()` and
    # `Session::shaders`.
    cargo test -q -p fulgurite-shell --features fonts,shader --test shader_table
    # M90/T90.6: the tray's seam -- `Session::tray_model` across a swap
    # (`hot::boot`, behind `reload`) and `Session::menu_state`, with the
    # features named rather than left to `--workspace`'s unification.
    cargo test -q -p fulgurite-shell --features fonts,reload --test tray_seam
    # M90/T90.7 (docs/plan-iced-roadmap.md §3.1, second review X7): the
    # window crate's default-off `tray` (`ksni` over D-Bus) -- `Win`'s tray,
    # `UserEvent::Menu`, `app.tray` -- linted with the agent and hot reload
    # that its code is cfg'd against, and documented with the feature on;
    # and examples/tray, whose binary requires `tray` (its manifest says why).
    cargo clippy -q -p fulgurite-winit --features tray --all-targets -- -D warnings
    cargo clippy -q -p fulgurite-winit --features tray,hot,agent --all-targets -- -D warnings
    cargo clippy -q -p tray --features tray,everything --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc -q -p fulgurite-winit --no-deps --features tray
    # M98/T98.34 (R-m-platform-3): a tray that cannot start says so through
    # the program's diagnostic hook, not stderr (a unit test under `tray`,
    # which no other run builds); and K82d's line, now said through the
    # hook, keeps the text `scripts/gpu_parity.sh` parses (under `gpu`).
    ./scripts/tests_ran.sh --passed 1 cargo test -q -p fulgurite-winit --features tray --lib tray::tests
    ./scripts/tests_ran.sh --passed 1 cargo test -q -p fulgurite-winit --features gpu --lib gpu::tests
    # M99/T99.16 (R-i-platform-3): a swap's adopt tells a session what a
    # window's open tells it -- the loop's own handlers, without a window,
    # under `hot`, which no other run builds. M99/T99.17 (R-n-reload-2):
    # the watcher follows what a build reads, on a temporary crate.
    # M100/T100.34 (R-o-platform-3): the bar's header comes from the swap
    # that wrote it, not from a later install. M102/T102.16: a window
    # rebuilds its library in the profile it was built in.
    ./scripts/tests_ran.sh --passed 5 cargo test -q -p fulgurite-winit --features hot --lib hot_tests
    # M102/T102.11 (R-g-close-76): the window's exit waits for a reply in
    # flight -- `ended`, `run`'s tail, under `agent`, which no other lib run
    # names.
    ./scripts/tests_ran.sh --passed 1 cargo test -q -p fulgurite-winit --features agent --lib tests::the_exit_waits_for_a_reply_in_flight
    # M83/T83.6: `ShaderView` -- its role row in a build that has it (the
    # `a11y`-alone run above excuses it through FEATURE_GATED), and its
    # damage gates through a `Host` and the journal, behind the agent's
    # `shader` (the dev-dependency cannot carry it; its manifest says why).
    cargo test -q -p fulgurite-widgets --features a11y,shader --test a11y_roles
    cargo test -q -p fulgurite-agent --features shader --test damage_shape
    # M64/T64.0: the bench forwarder's shader-bracket leg, which only a
    # build with core's `shader` compiles (benches/tests/paint_sink.rs).
    out=$(cargo test -q -p benches --features fulgurite/shader --test paint_sink 2>&1) || { echo "$out"; exit 1; }; echo "$out" | grep -q '^test result: ok. 3 passed' || { echo "$out"; echo "dev-shape: FAIL -- the forwarder's shader leg did not run its three tests"; exit 1; }
    # M83/T83.3 (owner decision D3): every `match` over `Cmd` compiler-checked
    # with the shader variants absent and present. wgpu is included: a check
    # needs no adapter. The arms outside the core are `cfg(fulgurite_shader)`,
    # from each crate's build.rs, so the "on" build is the unified one.
    cargo check -q --workspace --all-targets
    cargo check -q --workspace --all-targets --features fulgurite/shader
    cargo clippy --workspace --all-targets --exclude fulgurite-wgpu -- -D warnings
    cargo clippy --workspace --all-targets --exclude fulgurite-wgpu --features fulgurite/shader -- -D warnings
    # M94/T94.24 (R-h-close-58): `fulgurite-reload` without `window`, which
    # both lines above unify on (`fulgurite-macros` takes it with `window`
    # as a dev-dependency); its two feature sets are none and `window`.
    cargo clippy -q -p fulgurite-reload --all-targets -- -D warnings
    # M83/T83.4: the shell's and the window's own `shader` (the table's
    # contents, `Program::shaders`, `Host::set_shaders`), which neither line
    # above turns on.
    cargo clippy -q -p fulgurite-shell -p fulgurite-winit --all-targets --features fulgurite-shell/shader,fulgurite-shell/fonts,fulgurite-winit/shader -- -D warnings
    # M83/T83.6: the widgets' `shader` (`ShaderView`), the agent's (its
    # damage gates) and the showcase's (the demo and its shader table).
    cargo clippy -q -p fulgurite-widgets -p fulgurite-agent -p showcase --all-targets --features fulgurite-widgets/shader,fulgurite-agent/shader,showcase/shader -- -D warnings
    # M83/T83.2: glasswall's default-off `custom-backend` (a program's own
    # backend through `Program::backend_with`), linted with the feature on.
    cargo clippy -q -p glasswall --features agent,custom-backend --all-targets -- -D warnings
    # M83/T83.7: examples/shader's binary requires its own `shader` (its
    # manifest says why: a member's features unify into every `--workspace`
    # build), so the lines above skip it. Its tests and lint, here.
    cargo test -q -p shader --features shader
    cargo clippy -q -p shader --all-targets --features shader,agent,everything -- -D warnings
    # M83/T83.8: fixtures/hot-window's default-off `shader` (`#swatch` and the
    # program's table), which no line above turns on.
    cargo clippy -q -p hot-window --all-targets --features hot,agent,shader -- -D warnings
    # M102/T102.16: the showcase's default-off `hot` (its library's export,
    # `hot_program`), which no line above turns on.
    cargo clippy -q -p showcase --features hot,agent -- -D warnings
    # M84/T84.1 (docs/plan-iced-roadmap.md §3.1): the shell's default-off
    # `image` -- the PNG and GIF decoders and their gates, linted and
    # documented with the feature on, since the workspace lines build the
    # shell without it. Here rather than beside `just simd`'s clippy line,
    # which `just test` does not run.
    cargo test -q -p fulgurite-shell --features image --test image_decode
    # M84/T84.8: the video's headless gates feed it from a `GifFeed`.
    cargo test -q -p fulgurite-shell --features image --test video
    # M84/T84.8: K84e's arm builds (it runs by hand; docs/results-images.md).
    cargo build -q -p benches --features image --bin video_rate
    cargo clippy -q -p fulgurite-shell --features image --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc -q -p fulgurite-shell --no-deps --features image
    # M86/T86.1 (docs/plan-iced-roadmap.md §3.1, second review X7): the
    # core's additive `transitions` -- the blend in `ops::shaded`. No
    # workspace crate enables it since M64/T64.13, so this is the only line
    # that lints and documents it.
    cargo clippy -q -p fulgurite --features transitions --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc -q -p fulgurite --no-deps --features transitions
    # A fresh doc dir: rustdoc 1.94 panics in its search index
    # (`search_index.rs:478`) on a stale `target/doc` after large edits —
    # seen twice on 2026-09-24, gone both times with the directory. An
    # ICE in the gate is a gate that cries wolf.
    rm -rf target/doc
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --exclude fulgurite-wgpu
    # M54/T54.1: `a11y` without `observe` is a third doc build of the core --
    # the workspace's unifies `observe` on, so a link to an `observe`-only
    # item from `a11y` code resolves there and fails for the feature alone.
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite --no-deps --features a11y
    # M83/T83.3: `shader` adds public items (`ShaderId`, `Painter::shader`);
    # T83.4 adds the shell's (`ShaderDesc`, `Program::shaders`, the table's
    # contents) and the window's (the `ShaderDesc` re-export), with
    # `fonts` so `Session::shaders` is documented; T83.6 adds the widgets'.
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite -p fulgurite-shell --no-deps --features fulgurite/shader,fulgurite-shell/shader
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite-shell -p fulgurite-winit --no-deps --features fulgurite-shell/shader,fulgurite-shell/fonts,fulgurite-winit/shader
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite-widgets --no-deps --features fulgurite-widgets/shader,fulgurite-widgets/a11y
    # M48/T48.9: the core's `observe` without the widgets' must not
    # build, and the matched build must. Compiles, so not in `static`.
    ./scripts/check_feature_seam.sh
    # Last: no test binary above may have been emptied by a cfg without
    # saying why (scripts/zero-tests.allow).
    ./scripts/check_test_counts.sh

# Every library under crates/ tested ALONE, so no manifest passes by
# leaning on a feature a neighbour turns on (M43/T43.6, R13-F7 -- the
# agent's tests passed in `--workspace` only). Not in `test`: it re-resolves
# features nine times. `just ci` (T43.13) runs it.
test-crates *names:
    ./scripts/test_crates.sh {{ names }}

# The text tests against the committed face, and system font discovery
# under a requirement (M43/T43.11, docs/plan-gate-hygiene.md §2.2) --
# with the fallback faces (M45/T45.3), which are the system's too. The
# shaping tests used to return early -- passing -- with no system face.
# Some tests still need one, not only `font_discovery`: the ones about
# the system's faces, and the ones that need a bold face or Noto's
# metrics, which the committed face lacks. They are named in
# scripts/fonts_masked.sh, and under FULGURITE_REQUIRE_FONTS=1 (set here,
# and for dev-shape's nextest run, unless FULGURITE_ALLOW_SKIP=1) they fail
# rather than skip. `fonts_masked.sh` hides the machine's fonts and proves
# both halves: the committed-face tests run with no skip, and the system-face tests
# fail by name (M91/T91.1). In `dev-shape`.
fonts:
    #!/usr/bin/env bash
    set -euo pipefail
    FULGURITE_REQUIRE_FONTS=$(./scripts/requirement.sh fonts "discovery and the system-face tests"); export FULGURITE_REQUIRE_FONTS
    cargo test -q -p fulgurite-shell --features fonts --test shaping --test glyph_placement --test font_discovery --test font_fallback
    cargo test -q -p fulgurite-shell --features fonts --test font_discovery -- --nocapture | grep '^fonts:'
    ./scripts/fonts_masked.sh
    # M92/T92.11: a second window parses no face the first parsed, and its
    # font heap is at most 10% of the first's -- counted, on the pinned
    # face and on the system's; and a swap whose source did not change
    # parses nothing. Its figures are printed. Refused at fewer than three
    # tests, so a feature split cannot compile the gate away.
    out=$(cargo test -q -p fulgurite-shell --features fonts --test font_sharing -- --nocapture --test-threads 1 2>&1) || { echo "$out"; exit 1; }
    echo "$out" | grep -a 'font-sharing \['
    echo "$out" | grep -q '^test result: ok. 3 passed' || { echo "fonts: FAIL -- font_sharing did not run its three tests"; exit 1; }
    # M92/T92.12: a fallback face is asked whether it has a character from
    # its character map, and only the face that draws it is parsed. The
    # map against fontdue's parse over every codepoint (`font_coverage`),
    # and what a question costs against the face's full parse, in heap
    # (`font_heap`'s `mod coverage`; the kill rule's 10% is asserted per
    # face) and in time, printed and not judged (M95/T95.14: a wall-clock
    # pair, which load moves). Their figures are printed; refused at fewer
    # tests than each binary holds.
    out=$(cargo test -q -p fulgurite-shell --features fonts --test font_coverage -- --nocapture --test-threads 1 2>&1) || { echo "$out"; exit 1; }
    echo "$out" | grep -a 'font-coverage \['
    echo "$out" | grep -q '^test result: ok. 4 passed' || { echo "fonts: FAIL -- font_coverage did not run its four tests"; exit 1; }
    out=$(cargo test -q -p fulgurite-shell --features fonts --test font_heap -- --nocapture --test-threads 1 coverage 2>&1) || { echo "$out"; exit 1; }
    echo "$out" | grep -a 'font-coverage \['
    echo "$out" | grep -q '^test result: ok. 2 passed' || { echo "fonts: FAIL -- font_heap's coverage arm did not run its two tests"; exit 1; }
    # M92/T92.13: a face's bytes are held once -- by the unparsed bold
    # face, by `vector-text`'s outlines and by the shaper, which leaks a
    # reference and not a copy; and a static face named in a source is one
    # copy per process (`font_heap`'s `mod held`). Counted in the default
    # build and with both features that keep bytes, where K81c's test
    # holds a `Complex` stack to a `Basic` one. Figures printed; refused
    # at fewer tests.
    out=$(cargo test -q -p fulgurite-shell --features fonts --test font_heap -- --nocapture --test-threads 1 held 2>&1) || { echo "$out"; exit 1; }
    echo "$out" | grep -a 'font-bytes \['
    echo "$out" | grep -q '^test result: ok. 3 passed' || { echo "fonts: FAIL -- font_heap's held arm did not run its three tests"; exit 1; }
    out=$(cargo test -q -p fulgurite-shell --features fonts,shaping,vector-text --test font_heap -- --nocapture --test-threads 1 held a_complex_stack vector_text_keeps 2>&1) || { echo "$out"; exit 1; }
    echo "$out" | grep -a 'font-bytes \[\|^resident after\|^vector-text:'
    echo "$out" | grep -q '^test result: ok. 5 passed' || { echo "fonts: FAIL -- font_heap did not run its five byte-holding tests with shaping,vector-text"; exit 1; }
    cargo test -q -p fulgurite-text --test shaping
    cargo test -q -p embedded --test baked_face
    # M81/T81.1 (docs/plan-iced-roadmap.md §3.1): the shell's default-off
    # `shaping` linted and documented with the feature on, from the task
    # that adds it -- the workspace lines build default features only.
    cargo clippy -q -p fulgurite-shell --features shaping --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc -q -p fulgurite-shell --no-deps --features shaping
    # M92/T92.16 (docs/seams-decision.md §5): the shell's `session` alone
    # -- a session, a backend and the fonts object, with no fontdue --
    # linted and documented; and the text-paint seam's second
    # implementation run as its own package, where nothing unifies
    # `fonts` in: a painter over a baked face, through the canvas, a
    # session and a wrapper backend (and since M92/T92.56 the wrapper's
    # vsync, and since M63/T63.3 a line's alignment). Refused at fewer than seven tests, and if a font library is in
    # its graph.
    cargo clippy -q -p fulgurite-shell --features session --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc -q -p fulgurite-shell --no-deps --features session
    out=$(cargo test -q -p text-paint --test seam -- --nocapture 2>&1) || { echo "$out"; exit 1; }
    echo "$out" | grep -a 'baked face, \|a wrapper told\|face changed under\|#label '
    echo "$out" | grep -q '^test result: ok. 7 passed' || { echo "fonts: FAIL -- text-paint's seam did not run its seven tests"; exit 1; }
    # ... and the GPU renderer's own graph, which named the stack until
    # T92.16 and names the fonts object now.
    for p in text-paint fulgurite-wgpu; do
        tree=$(cargo tree -p "$p" -e normal --prefix none) || { echo "fonts: FAIL -- cargo tree failed for $p"; exit 1; }
        n=$(printf '%s\n' "$tree" | grep -cE '^(fontdue|ttf-parser|rustybuzz) v' || true)
        echo "$p: $n font-library crates in its own graph, of $(printf '%s\n' "$tree" | sort -u | grep -c .) (bound 0)"; [ "$n" -eq 0 ]
    done
    # M81/T81.3: the `Complex` gates and the `Basic` checksum with the shaper
    # compiled in -- the pins, centring, containment, line height and the
    # ellipsis, K81c's heap, and `mod complex`'s allocations.
    cargo test -q -p fulgurite-shell --features fonts,shaping --test paint_shaped --test basic_placements --test glyph_placement --test text_containment --test line_height --test font_heap --test alloc_gate --test shaping
    # M81/T81.7: the phase probe (K81d), where phases occur, and the pinned
    # bearing-fraction offset T81.8 flips.
    cargo test -q -p fulgurite-shell --features fonts,shaping --test subpixel_phase
    # M81/T81.5: caret, selection and hit test over bidi runs; M100/T100.29:
    # a rich paragraph's words, placed left to right (a documented limit).
    cargo test -q -p fulgurite-shell --features fonts,shaping --test bidi_caret --test bidi_wrap_carets --test rich_word_order
    # M81/T81.4: `Program::shaping` through `Local` and an `Offscreen`, the
    # audit and the scale drag under `Complex`, and the showcase's `--demo`
    # following its program's mode.
    cargo test -q -p fulgurite-shell --features fonts,shaping,agent --test program --test agent_audit_face --test scale_memo
    ./scripts/tests_ran.sh cargo test -q -p showcase --features shaping shaping_shot
    # M82/T82.7 (docs/plan-iced-roadmap.md §3.1): the shell's default-off
    # `vector-text` -- outlines from the measurer (`vector_text`, with
    # `ComplexText`'s arm under `shaping` too) and the face bytes it keeps
    # (`font_heap`), linted and documented with the feature on, since the
    # workspace lines build the shell without it.
    cargo test -q -p fulgurite-shell --features vector-text --test vector_text --test font_heap
    cargo test -q -p fulgurite-shell --features vector-text,shaping --test vector_text
    cargo clippy -q -p fulgurite-shell --features vector-text --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc -q -p fulgurite-shell --no-deps --features vector-text

# Security advisories, offline, against deny.toml's accepted list: a NEW
# advisory fails (M43/T43.12). `cargo deny fetch` refreshes the database.
deny:
    ./scripts/check_deny.sh

# The firmware's two linked-binary gates (M43/T43.13): zero framework
# statics (check_bss.sh) and .text under its ceiling AND within 1% of
# docs/results-embedded.md's headline (check_text.sh). In `test`, not only
# in `thumb`: a merge of two branches that each grew .text left the
# headline 1.14% stale with every every-commit gate green, because these
# ran only under `check` (c0c2cfd). Two thumb builds of core and the
# fixture since D15 of docs/plan-goal-fixes-d06e7bec.md: the gated `size`
# profile, whose bytes are judged, and `release`, whose symbol names are
# read (scripts/lib/firmware.sh, "WHY THERE IS A NAMES BUILD"). Under a
# second warm.
firmware:
    ./scripts/probe.sh thumb
    ./scripts/check_bss.sh
    ./scripts/check_text.sh
    # M61/T61.3, kill rule K1: the firmwares with their sheet authored as
    # .lss link byte-identical .text and .rodata (docs/plan-lss.md §5).
    ./scripts/check_lss_parity.sh
    # M92/T92.30: the frame driver's price on a firmware, re-measured, so
    # the decision that no firmware runs on it stays checkable.
    ./scripts/driver_twins.sh
    # M92/T92.91: a wrapper that is a tree's root adds its entries to the
    # image and not the padded array they were built in. M92/T92.98: so
    # does a generic derived struct, held to K4 over its concrete twin.
    ./scripts/wrapper_tables.sh

# The four fixtures. Until today none of these ran in the gate; three of them
# assert. miri-smoke runs in `release-shape` above -- it contains zero
# `assert!`, so it proves only that no path panics or aborts, which is still
# the cheapest whole-core exercise available.

# The counter, the M8/M9 form, the tally's two headless drives, the
# alloc-free embedded frame, and the hot-reload swap. The form drives a
# `ScrollView` with real wheel events and renders a `TextInput` through the
# real rasteriser: unit tests count display-list commands, which is not the
# same as knowing a widget paints where it claims to.
fixtures:
    cargo run -p counter -- {{ justfile_directory() }}/target/counter.ppm
    cargo run -p form -- {{ justfile_directory() }}/target/form.ppm
    # M60/T60.4: the tally's session, through the agent protocol and then
    # the harness -- both assert, and both boot the program the window runs.
    cargo run -q -p counter-window -- --drive
    cargo run -q -p counter-window -- --drive2
    cargo run -p embedded --bin embedded
    ./scripts/hot_reload_demo.sh
    ./scripts/abi_stamp.sh
    ./scripts/window_reload_demo.sh
    cargo run -q -p miri-reload
    ./scripts/reload_gating.sh
    # M61/T61.3: an edited .lss rebuilds the crate that includes it.
    ./scripts/lss_tracking.sh

# Every refusal, planted (M43, docs/plan-gate-hygiene.md §2.4): each check
# runs green on an unmodified copy of the tree, then each plant under
# scripts/selftest/plants/<tier>/ edits the copy and its check must go red
# BY NAME. scripts/selftest/run.sh's header is the format. Wired in by
# M43/T43.15: `selftest` in `test` (inside §5's 30 s budget), `selftest-build`
# in `check`, `selftest-slow` and `selftest-live` in `just ci`. A check
# replaced by `exit 0` now fails `just test` with `stayed green`.

# The no-compile plants: the drift checks in `static`, and the locks.
selftest:
    ./scripts/selftest/runner_selftest.sh # M99/T99.24: the runner refuses a plant whose EXPECT matches its check's green output, and still runs a by-name one
    ./scripts/selftest/run.sh static

# The plants that need cargo: forbid(unsafe), firmware, goldens, skips.
selftest-build:
    ./scripts/selftest/run.sh build

# The const-budget plants, each built three times (minutes).
selftest-slow:
    ./scripts/selftest/run.sh slow

# The live plants (M42): the drive harness's refusals, each shown red in a
# scratch copy. Needs a display; exits 77 without one.
selftest-live:
    ./scripts/selftest/live.sh

# M42/T42.7: the adversary's planted weakness proves it is one -- the real
# drive catches the widget defect, the planted drive does not. Needs a display.
adversary-plant:
    ./scripts/drive/plants/adversary_plant.sh

# ---------------------------------------------------------------------------
# Pre-push / CI
# ---------------------------------------------------------------------------

# Before calling work done: everything in `test`, the structural scans
# (`scans`, M98/T98.7), the `check-extra` builds, and every live gate.
# **No display is a failure**, not "skipped" and green (R17-F8): `live`
# exits 77, and so does `check`, unless FULGURITE_ALLOW_SKIP=1.
check: test scans check-extra selftest-build live

# **Tier 1: what a hosted runner runs on every push** (owner, 2026-10-08;
# docs/results-ci-time.md, "Tier 1"). A subset of `check` chosen for
# minutes on four vCPUs: the static drift checks, licences, the core's
# release shape, the default workspace's tests and lints, and a live
# smoke (the counter window, and the widget drive's `Boundaries` leg).
# Everything else -- the other legs and live gates, the GPU, feature
# combinations, firmware, the selftests -- is `just ci`, run locally.
# `.github/workflows/ci.yml` runs these recipes one per step.
ci-fast: static deny release-shape lint-fast test-fast live-fast

# Tier 1's lint: clippy over the default workspace. Its own recipe so the
# workflow runs it on its own runner, beside the tests.
lint-fast:
    cargo clippy --workspace --all-targets --exclude fulgurite-wgpu -- -D warnings

# Tier 1's tests: the default workspace under nextest, and its doctests.
test-fast:
    @command -v cargo-nextest >/dev/null || { echo "test-fast: FAIL -- cargo-nextest is a prerequisite: cargo binstall cargo-nextest" >&2; exit 1; }
    # Not under FULGURITE_REQUIRE_FONTS, unlike `dev-shape` (M91/T91.1):
    # the runner installs Noto and DejaVu but no CJK face, which
    # `font_fallback` requires. The local `just ci` holds the requirement.
    # The display is required (M94/T94.13, R-h-gates-1): `agent_transport`
    # opens a window, and the workflow runs this step under xvfb-run.
    FULGURITE_REQUIRE_DISPLAY=$(./scripts/requirement.sh test-fast "agent_transport's window") cargo nextest run --workspace --exclude fulgurite-wgpu
    cargo test --doc --workspace --exclude fulgurite-wgpu

# Tier 1's live smoke. Needs a display (Xvfb on the runner); like every
# live gate it exits 77 without one.
live-fast:
    ./scripts/live_gate.sh
    FULGURITE_DRIVE_LEGS=Boundaries ./scripts/widget_drive.sh

# Every live gate, one line each and a total (M43/T43.13, §2.2 of
# docs/plan-gate-hygiene.md): `name: pass | FAIL | skip(77) -- reason`.
# Fails on a FAIL; a skip fails too (exit 77) unless FULGURITE_ALLOW_SKIP=1.
# `just live widget-drive tasks-drive` runs those two. Ports come from
# FULGURITE_LIVE_PORT_RANGE when set (scripts/live/launch.py).
live *names:
    ./scripts/live.sh {{ names }}

# The whole gate set against a commit, in the clean worktree target/ci/wt,
# with a record at target/ci/<sha>.json (scripts/ci.sh's header is the
# design). `just ci`, `just ci <sha>`, `just ci --only static,firmware`.
ci *args:
    ./scripts/ci.sh {{ args }}

# Is there a green `just ci` record for this commit? A milestone is not
# done until there is (docs/plan-m38-fixes.md §5). `--allow-skip` accepts
# a record whose skips FULGURITE_ALLOW_SKIP=1 let through -- only those,
# and only on a record of the full step set at that commit (M96/T96.7).
ci-verify *args:
    ./scripts/ci_verify.py {{ args }}

# Opt in to a pre-commit hook that runs `just static`. A convenience that
# `--no-verify` bypasses; `just ci` is the gate. Sets core.hooksPath, which
# every worktree of this repository shares.
install-hooks:
    git config core.hooksPath scripts/hooks
    @echo "install-hooks: core.hooksPath=scripts/hooks (pre-commit runs just static)"

# The live gate's time budgets, judged: click-to-present latency at most
# 100 ms and frame p95 at most 16 ms (scripts/ui_check.py). A measurement,
# not a gate: `just live-gate` keeps the checks load cannot move (every
# click's frame timed) and prints these unjudged
# (docs/results-load-independence.md). Wait for a quiet machine.
ui-budgets:
    FULGURITE_MEASURE=1 ./scripts/live_gate.sh

# K88c, the GPU readback's kill rule (docs/plan-platform-requests.md),
# judged: a measurement, not a gate, since a time on a machine in use is
# not a pre-commit check (docs/results-load-independence.md). `just gpu`
# runs the same test for its setup and prints the time unjudged. Release,
# as docs/results-gpu.md's figure was taken; wait for a quiet machine.
readback-cost:
    FULGURITE_MEASURE=1 FULGURITE_REQUIRE_GPU=1 ./scripts/tests_ran.sh cargo test --release -p fulgurite-wgpu --test parity readback_cost -- --nocapture

# Run a timing under the one bench lock every worktree shares, with
# `uptime` before and after, marked LOADED when the load average says the
# machine was busy (scripts/bench_lock.sh). M44, M45, M46 and M55 cite it.
# `just bench-lock cargo run --release -p benches --bin grid`.
bench-lock +cmd:
    ./scripts/bench_lock.sh {{ cmd }}

# The `check`-only half, split out so CI can run it as its own step.
#
# `cargo fmt --all --check` is deliberately NOT here: it is red at 63 sites
# even with rustfmt.toml's `use_small_heuristics = "Max"`, because the
# remaining sites are hand-packed layouts stable rustfmt cannot express. See
# rustfmt.toml. Turning it on is a decision to accept a reformat, not a
# decision CI gets to make.

# Release-shape rustdoc, binsize, and the exhaustive f32 check.
check-extra: floats thumb wire32 index32 stack gpu simd threads book agent-symbols clipboard-image-symbols tray-symbols release-window-shape consumer-sizes backends cross-check mobile-clippy compare-smoke compare-embedded-smoke shell-debug-assertions core-all-features
    # Release-shape rustdoc: `--workspace` hides broken links that point at
    # items which only exist behind `observe`/`reload`.
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite --no-deps
    # M92/T92.94 (R-g-close-46): the alloc tier's docs. A link to an item
    # only `std` has (`Node::take_menu`, `App::job_for`, the request
    # queue) resolves in every build above and failed here: 5 unresolved
    # links, and no recipe built this tier. The firmware fixture's leaf
    # tier is held too (M92/T92.96): it linked the core's `DisplayList`,
    # which that tier lacks. And the core's own leaf tier (M92/T92.100,
    # R-g-close-51): 30 unresolved links in eight files, module docs
    # naming the arena containers, the display list and `Incremental`.
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite --no-deps --no-default-features --features alloc
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite --no-deps --no-default-features
    RUSTDOCFLAGS="-D warnings" cargo doc -p embedded --no-deps
    cargo build --release -p binsize
    @ls -l target/release/binsize | awk '{print "binsize: " $5 " bytes"}'

# M48/T48.12: a window built without `agent` links no agent symbols, and
# the agent build is the positive control. Two release builds.
agent-symbols:
    ./scripts/check_agent_symbols.sh

# M88/T88.5: a window built without `clipboard-image` links no `image`
# crate, the build with it is the positive control, and the stripped
# showcase delta is printed beside K2's 3 MB. Two release builds.
clipboard-image-symbols:
    ./scripts/check_clipboard_image_symbols.sh

# M90/T90.7: a window built without `tray` links no `ksni`, the tray build
# is the positive control, and K90c's size clause: the stripped release
# showcase without `a11y`, plain and with `tray`, against the owner's
# 3,300,000 B (re-budgeted 2026-10-07); `tray-no-tracing` and the size
# recipe printed beside it. Twelve release builds.
tray-symbols:
    ./scripts/check_tray_symbols.sh

# A release window without `reload` links no panic-recovery code, and one
# with it does -- the `cfg` shown switching both ways (M52, F-NEW-3;
# docs/plan-embedded-footprint.md §2.2). Two release builds of
# examples/minimal, so `check-extra` and not `test`.

# Recovery symbols in a release window: 0 without `reload`, above 0 with it
# -- and `.lss` reader symbols the same way (M61, K3).
release-window-shape:
    ./scripts/release_window_shape.sh
    # M61/T61.6, kill rule K3: nor any `.lss` reader (docs/plan-lss.md §5).
    ./scripts/check_lss_release.sh
    # M92/T92.2 (R-g-mem-11): the same binary's `.text`, within 2% of the
    # headline row in docs/results-embedded.md.
    ./scripts/check_minimal_size.sh

# M101/T101.3 (docs/plan-measured-regressions.md, Q5): the default
# desktop's `.text` and the Android release package against the absolute
# ceilings of docs/results-consumers.md, "The size ceilings". Unlike the
# +-2% headline above, these never re-anchor: growth in small steps adds
# up until it fails. The desktop first, so a skipped package (77, no NDK
# or cargo-apk) never hides it. In `check-extra`.
consumer-sizes:
    ./scripts/check_consumer_sizes.sh desktop
    ./scripts/check_consumer_sizes.sh android

# M92/T92.20, T92.21: each single back-end set of the window crate (X11
# only, Wayland only, one GPU back end) and of the GPU crate lints, passes
# its tests and links, and a build with no back end is refused by name.
# The crate graphs are `scripts/check_backend_sets.sh` in `static`; a
# window on each set is `just live`'s live-gate-x11 and live-gate-wayland.
backends:
    ./scripts/check_backend_builds.sh

# M92/T92.25 (R-g-deps-6): the shell's tests with its debug assertions
# ON, which is what a consumer's `cargo test` builds (the dev-profile
# override in this workspace's manifest reaches no one else) and what no
# other recipe here does. The script asserts the setting took. In
# `check-extra`.
shell-debug-assertions:
    ./scripts/shell_debug_assertions.sh

# The GPU backend (T15.12), which `test` excludes for compile time.
# Its own tests are the backend-parity gate: the same display list
# rendered by `software::Canvas` and by wgpu, compared pixel by pixel
# region by region, each against its own bound (M51/T51.1, docs/results-gpu.md
# §2b), plus the partial-redraw property that
# `damage_oracle.rs` holds the software path to. The tests themselves skip
# when no adapter is present — a machine with no GPU is the configuration
# the CPU fallback exists for — but THIS recipe is the gate that claims a
# comparison happened, so it requires one (FULGURITE_REQUIRE_GPU=1) unless
# FULGURITE_ALLOW_SKIP=1 says otherwise (docs/results-gpu.md).

# The rasteriser's SIMD path (M17/T17.1). Default-OFF, so `just test`
# builds the scalar one; this proves the vector one is byte-identical
# rather than merely close, which is the whole basis for offering it --
# and, with the test-only `raster-counters` feature, that each of the three
# vector branches actually ran (M50/T50.5: compiling one out left the
# byte-identity tests green, because the scalar path draws the same bytes).

# The SIMD rasteriser: byte-identity against the scalar path, and lint.
simd:
    cargo test -p fulgurite-shell --features simd,raster-counters --test simd_shadow -- --nocapture
    cargo test -p fulgurite-shell --features simd,raster-counters --test wide_stores -- --nocapture
    # M92/T92.64: the row kernels against the per-pixel reference.
    cargo test -p fulgurite-shell --features simd,fonts,raster-counters --test blend_rows -- --nocapture
    cargo test -p fulgurite-shell --features simd --test damage_oracle
    cargo clippy -p fulgurite-shell --features simd --all-targets -- -D warnings

# Band-parallel rasterisation (M17/T17.4). Default-OFF and desktop-only.
# The comparison cannot happen inside one binary -- the split is a cargo
# feature -- so the same scenes are rendered by both builds and their
# checksums diffed.

# The threaded rasteriser: byte-identity against the single-band render.
threads:
    ./scripts/check_banded.sh
    cargo clippy -p fulgurite-shell --features threads,fonts --all-targets -- -D warnings
    cargo test -q -p fulgurite-shell --features threads,fonts --test damage_oracle
    # M50/T50.0: shaping per visible run when banded (R8-F2), and a banded
    # frame's allocations on every thread (R18-F4), in its own binary.
    cargo test -q -p fulgurite-shell --features threads,fonts --test banded
    # M92/T92.65: a store with no image drawn still bands, counted.
    ./scripts/tests_ran.sh cargo test -q -p fulgurite-shell --features threads,fonts,raster-counters --test banded a_store_with_no_image_drawn_still_bands -- --nocapture
    cargo test -q -p fulgurite-shell --features threads,fonts,raster-counters --test alloc_gate_threads -- --nocapture
    # R-k-close-19: every worker's scratch levelled to the pool's largest,
    # so a busy machine's strip order cannot make a worker grow its own.
    ./scripts/tests_ran.sh cargo test -q -p fulgurite-shell --features threads --lib level_tests -- --nocapture
    # M92/T92.64: the row kernels against the per-pixel reference, banded.
    cargo test -q -p fulgurite-shell --features threads,fonts,raster-counters --test blend_rows -- --nocapture
    # M50/T50.5: reachable from the window crate (R6-F5).
    cargo test -q -p fulgurite-winit --features threads --test raster_features -- --nocapture

# The GPU backend: build, lint, and compare its pixels with the software canvas.
gpu:
    #!/usr/bin/env bash
    # **A skip is not a pass** (M43/T43.10, docs/plan-gate-hygiene.md §2.2).
    # With no adapter the parity tests return early, and libtest swallows
    # their "skipping" line on a pass -- so this recipe used to be green on
    # a machine that compared nothing (R17-F6). It requires the adapter
    # unless FULGURITE_ALLOW_SKIP=1, and prints the one it used.
    set -euo pipefail
    FULGURITE_REQUIRE_GPU=$(./scripts/requirement.sh gpu "the tests that need an adapter"); export FULGURITE_REQUIRE_GPU
    # nextest: concurrent headless devices in ONE process deadlock in the
    # driver when no X server is reachable (docs/results-ci-time.md, "A
    # hung step"); a process per test does not, and a hung test is killed.
    command -v cargo-nextest >/dev/null || { echo "gpu: FAIL -- cargo-nextest is a prerequisite: cargo binstall cargo-nextest" >&2; exit 1; }
    # R-g-close-80: on NVIDIA's EGL wgpu 30 opens a GL 3.3 core context,
    # whose GLSL 330 has no storage buffers, so no GL device can run this
    # renderer there (docs/results-gpu.md, "NVIDIA's GL is a known limit").
    # Where NVIDIA's EGL is installed, the one test that asks for GL alone
    # runs under Mesa's EGL instead; every other test keeps the default.
    # Without Mesa's EGL beside NVIDIA's, that case cannot run: a refusal
    # unless FULGURITE_ALLOW_SKIP=1.
    nv_egl=/usr/share/glvnd/egl_vendor.d/10_nvidia.json
    mesa_egl=/usr/share/glvnd/egl_vendor.d/50_mesa.json
    gl_case='test(=the_options_choose_the_graphics_api)'
    if [ -f "$nv_egl" ]; then
        cargo nextest run -p fulgurite-wgpu -E "not $gl_case"
        if [ -f "$mesa_egl" ]; then
            __EGL_VENDOR_LIBRARY_FILENAMES="$mesa_egl" cargo nextest run -p fulgurite-wgpu --test own_device -E "$gl_case" --no-capture 2>&1 | grep -E '^apis|Summary'
        else ./scripts/requirement.sh --skipped gpu "NVIDIA's EGL and no Mesa EGL ($mesa_egl): the GL-alone case" || exit $?; fi
    else
        cargo nextest run -p fulgurite-wgpu
    fi
    cargo test --doc -p fulgurite-wgpu
    ./scripts/tests_ran.sh cargo test -q -p fulgurite-wgpu --test parity the_gpu_half_ran -- --nocapture | grep '^adapter:'
    # M92/T92.21: the suite again on a Vulkan-ONLY build, under lavapipe
    # (the one Vulkan adapter a machine without a GPU has). The adapter
    # line must name Vulkan: a build that still linked GLES could pass on
    # llvmpipe's GL instead. Without lavapipe it cannot run, which is a
    # refusal unless FULGURITE_ALLOW_SKIP=1.
    lvp=/usr/share/vulkan/icd.d/lvp_icd.json
    if [ -f "$lvp" ]; then
        VK_ICD_FILENAMES="$lvp" VK_DRIVER_FILES="$lvp" FULGURITE_REQUIRE_GPU=1 cargo nextest run -p fulgurite-wgpu --no-default-features --features vulkan
        line=$(VK_ICD_FILENAMES="$lvp" VK_DRIVER_FILES="$lvp" FULGURITE_REQUIRE_GPU=1 ./scripts/tests_ran.sh cargo test -q -p fulgurite-wgpu --no-default-features --features vulkan --test parity the_gpu_half_ran -- --nocapture | grep '^adapter:')
        echo "gpu: Vulkan-only build: $line (want: Vulkan)"
        grep -q '(Vulkan,' <<<"$line" || { echo "gpu: FAIL -- the Vulkan-only build did not open a Vulkan adapter" >&2; exit 1; }
    else ./scripts/requirement.sh --skipped gpu "no lavapipe ($lvp): the Vulkan-only build" || exit $?; fi
    # M51/T51.2 (R9-F6): Prefer::Auto on a machine whose ONLY adapter is a
    # CPU rasteriser keeps the software canvas. This machine is made into
    # one by pointing the Vulkan loader at lavapipe and the EGL loader at
    # nothing; FULGURITE_REQUIRE_CPU_ONLY=1 makes a visible GPU a failure
    # rather than "not run". Without lavapipe installed the step cannot
    # happen, which is a refusal unless FULGURITE_ALLOW_SKIP=1.
    # M93/T93.2 (R-g-close-70): and Auto's refusal starts no GL back end,
    # counted by the instances it opened.
    lvp=/usr/share/vulkan/icd.d/lvp_icd.json
    if [ -f "$lvp" ]; then
        VK_ICD_FILENAMES="$lvp" VK_DRIVER_FILES="$lvp" __EGL_VENDOR_LIBRARY_FILENAMES=/nonexistent.json FULGURITE_REQUIRE_CPU_ONLY=1 \
            cargo test -q -p fulgurite-winit --features gpu --test cpu_adapter -- --nocapture 2>&1 | grep -E "^(Auto:|Auto's refusal|adapters:|test result)"
    else ./scripts/requirement.sh --skipped gpu "no lavapipe ($lvp): the CPU-only machine" || exit $?; fi
    # M81/T81.3: both backends paint shaped -- the `Complex` parity region.
    # nextest's --no-capture runs one test at a time, with its prints.
    cargo nextest run -p fulgurite-wgpu --features shaping --test parity --no-capture 2>&1 | grep -E 'shaped region|Summary'
    cargo clippy -p fulgurite-wgpu --all-targets -- -D warnings
    cargo clippy -p fulgurite-wgpu --features shaping --all-targets -- -D warnings
    # M83/T83.3: the `cfg(fulgurite_shader)` arms linted, not only checked.
    cargo clippy -p fulgurite-wgpu --all-targets --features fulgurite/shader -- -D warnings
    cargo clippy -p fulgurite-winit --features gpu --all-targets -- -D warnings
    # M88/T88.5: the default-off `clipboard-image` linted (S3, §3.1), and
    # `serve_requests`' unit test run with it -- an image read asked of
    # the clipboard, not refused as unsupported. It adds no public item, so
    # there is no rustdoc line.
    cargo clippy -p fulgurite-winit --features clipboard-image --all-targets -- -D warnings
    ./scripts/tests_ran.sh cargo test -q -p fulgurite-winit --features clipboard-image --lib serve_requests
    # M83/T83.7: examples/shader on the GPU, the build `just shader-drive` runs.
    cargo clippy -q -p shader --features gpu,agent --all-targets -- -D warnings
    # M83/T83.8: the build `just hot-window-drive`'s GPU legs run.
    cargo clippy -q -p hot-window --features hot,agent,gpu,shader --all-targets -- -D warnings
    # M83/T83.4: `GpuBackend::set_shaders` keeps its owned copy under the
    # window crate's `shader`, which only a GPU build compiles.
    cargo clippy -p fulgurite-winit --features gpu,shader --all-targets -- -D warnings
    # M83/T83.5: the GPU split -- scissor, clip, region, refusal, content
    # key, order (`tests/shader.rs`); the `shader` parity region and the
    # two-shader allocation gate; the feature linted and its rustdoc built.
    cargo nextest run -p fulgurite-wgpu --features shader --test shader
    cargo nextest run -p fulgurite-wgpu --features shader --test parity --test alloc --no-capture 2>&1 | grep -E '^shader|two shaders|Summary'
    cargo clippy -p fulgurite-wgpu --features shader --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc -p fulgurite-wgpu --no-deps --features shader

# Prove `num::floor`/`num::ceil` bit-exact with std over all 2^32 f32
# bit patterns (M13/T13.2). Release-only: 13 s optimized, minutes in the
# gate's debug build, which is why it is `#[ignore]`d there.

# Exhaustive f32 check: num::floor/ceil vs std over all 2^32 inputs.
floats:
    ./scripts/tests_ran.sh cargo test --release -p fulgurite --lib num -- --ignored

# The core, no_std, for the M13 device (M13/T13.1). `--features alloc`
# rather than bare `--no-default-features`: with the std > alloc > none
# tiers the bare form means NEITHER, and Vec/String/VecDeque are still in
# the core until T13.4 -- so the stricter build is that task's gate, not
# this one. The thumb target is declared in rust-toolchain.toml (M43/T43.14),
# so no manual `rustup target add` is needed; it is here and not in
# `just test` for the cross build's cost.

# Regenerate the embedded fixture's baked face (M13/T13.7). Only needed
# when the size or the source font changes; the committed face.rs is
# checked byte-for-byte by fixtures/embedded/tests/baked_face.rs, against
# a live render and against the baker's own output. The baker takes a
# character set, a depth and a name for an application's own face
# (M92/T92.42): `cargo run -p bake-font` with no arguments says how.

# Re-bake fixtures/embedded/src/face.rs from a system TTF.
bake-font font="/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf" px="16":
    cargo run -p bake-font -- {{ font }} {{ px }} fixtures/embedded/src/face.rs

# Link a real thumbv7em firmware and print its sections (M13/T13.9).
# `cargo check` proves none of this: it type-checks and stops, with no
# codegen, no link and no .text. The numbers in docs/results-embedded.md
# come from here.

# The four firmwares, fixtures/binsize and examples/minimal under the
# `release`, `size` and `speed` profiles (M92/T92.2): the rows of
# docs/results-embedded.md, "The profile a consumer ships". A record.
profile-sizes *profiles:
    ./scripts/profile_sizes.sh {{ profiles }}

# The desktop rows of docs/results-consumers.md (M92/T92.5): crate count,
# `.text`, idle RSS, input latency and clean build time of
# `examples/minimal`, default and `--features gpu`. A record, except that
# the timings are judged by that document's "The timing rule" (median and
# p90 against ceilings, the maximum printed). `rss` and `latency` open
# windows on DISPLAY; the timings wait for a quiet machine.
# `just consumers first-frame` is the Android row's first frame, on an
# emulator (77 without the SDK); it is not in the default list.
# `just consumers count size` runs a subset.
consumers *what:
    ./scripts/consumer_builds.sh {{ what }}

# Where a consumer's bytes went between two commits (M101/T101.0,
# docs/plan-measured-regressions.md): `examples/minimal` or the Android
# library, built at both in worktrees under target/m101/, compared by
# section, by crate, by symbol and by instantiation count. A record.
# `just size-diff c2f8a505` compares M92's close with HEAD.
size-diff base head="HEAD" what="minimal":
    ./scripts/size_diff.sh {{ base }} {{ head }} {{ what }}

# Which commit moved a stage row of the frame arm (M101/T101.6): a
# bisect over the ancestry path, each step the row's own figure beside
# the good commit, interleaved on one pinned P-core, with the arm's
# instructions per frame printed beside it. Under the bench lock; a
# record, not a gate. `just stage-bisect 4259113b 7bbd0fbe "+render (damage)"`.
stage-bisect good bad row rows="3000":
    ./scripts/bench_lock.sh ./scripts/stage_bisect.sh {{ good }} {{ bad }} "{{ row }}" {{ rows }}

# The frame arm beside a baseline commit, judged by the timing rule
# (M101/T101.12, docs/results-consumers.md "The timing rule"): both builds
# at both commits, interleaved, pinned to one P-core as the owner ruled
# (2026-12-14); fails naming each judged row over its ceiling. Under the
# bench lock; a record, not a gate. Run at a milestone close beside
# `just compare`: `just frame-beside 6cbbc9eb`.
frame-beside base head="HEAD":
    ./scripts/bench_lock.sh ./scripts/frame_beside.sh {{ base }} {{ head }}

# Section sizes of a linked Cortex-M4F firmware (docs/results-embedded.md).
firmware-size:
    #!/usr/bin/env bash
    ./scripts/probe.sh thumb || exit $?
    # The path is cargo's report, not a guess (scripts/lib/firmware.sh),
    # so a CARGO_TARGET_DIR cannot leave this printing a stale binary.
    set -euo pipefail
    source scripts/lib/firmware.sh
    firmware_build
    echo "firmware: $FIRMWARE (profile $FIRMWARE_PROFILE, the gated one unless FULGURITE_FIRMWARE_PROFILE says otherwise)"
    size -A "$FIRMWARE" | grep -E '\.text|\.rodata|\.bss|\.data|Total'

# What fulgurite::driver costs a firmware over a hand-assembled loop
# (M92/T92.30): two twin binaries doing the same session, their `.text`
# and the difference beside K4. T92.30's kill fired on it, so no gated
# firmware runs on the driver; this FAILS if the difference ever comes
# within the bound, because then that decision should be reopened
# (docs/results-embedded.md, "The frame driver, on a firmware").
driver-twins:
    ./scripts/driver_twins.sh

# What a hand-written wrapper's tables cost a flash image (M92/T92.91):
# four firmwares, one with wrappers as fields and two with a wrapper as
# the tree, against a control. FAILS if a root wrapper adds more than
# twice its entries.
wrapper-tables:
    ./scripts/wrapper_tables.sh

# What one task costs the gated firmwares and the record binary
# `firmware_data` (M94, R-h-close-27), against a base commit (K4:
# docs/plan-iced-roadmap.md wrote it, M80/T80.0; docs/results-embedded.md
# owns its current figure). Both sides are built under the gated `size`
# profile (D15 of docs/plan-goal-fixes-d06e7bec.md) and the first line
# says so. Bounds are per binary, as plain words: `just firmware-delta
# <sha> firmware=0 firmware_interactive=256`; none means K4's
# `firmware_interactive=550`, and `print` records without failing.
firmware-delta base *bounds:
    ./scripts/probe.sh thumb || exit $?
    ./scripts/firmware_delta.sh {{ base }} {{ bounds }}

# Cortex-M4F no_std build of the core + fixture (docs/results-embedded.md).
thumb:
    ./scripts/probe.sh thumb
    # The middle tier: no std, an allocator present. This is the M13
    # device's shape (T13.0/T13.1).
    cargo check -p fulgurite --no-default-features --features alloc --target thumbv7em-none-eabihf
    cargo clippy -p fulgurite --no-default-features --features alloc --target thumbv7em-none-eabihf -- -D warnings
    # The strict tier: no std AND no alloc, where Vec, String, DisplayList
    # and the escape hatches cannot be *named* (T13.4). This is the strong
    # proof of the alloc-free path -- a panicking allocator only covers
    # paths that run; here the compiler says which line wanted one.
    cargo check -p fulgurite --no-default-features --target thumbv7em-none-eabihf
    cargo clippy -p fulgurite --no-default-features --target thumbv7em-none-eabihf -- -D warnings
    cargo check -p embedded --lib --target thumbv7em-none-eabihf
    # M92/T92.44 (R-g-widgets-5): a `Tree`, a `Pagination` and a
    # `RangeSlider` on the leaf tier, linked for the target. A record
    # binary, not one of the gated six (docs/results-embedded.md).
    cargo build -q -p embedded --bin firmware_data --features firmware --target thumbv7em-none-eabihf --profile size
    # The fixture's host tests, built ALONE so core stays no_std: this is
    # the only run of core's no_std `#[bind]` branch (M43/T43.8). The
    # requirement refuses the std answer a unified build would give.
    FULGURITE_REQUIRE_NOSTD=1 cargo test -p embedded
    # M92/T92.90: a row bind reads the application's state on the `alloc`
    # tier, two hosts of one program, against the same no_std core. Its
    # own line: it needs the fixture's `alloc` feature, which the leaf
    # tier's run above must not have.
    FULGURITE_REQUIRE_NOSTD=1 cargo test -p embedded --features alloc --test row_state
    # M92/T92.45 (R-g-robust-4): a frame that outgrows a 64 KB heap ends
    # the program on that tier, and one that fits completes.
    FULGURITE_REQUIRE_NOSTD=1 cargo test -p embedded --features alloc --test heap_exhaustion
    # M92/T92.41: the device canvas, a `no_std` crate of its own. Checked
    # and linted for the target at the leaf tier and with every feature
    # (`alloc` is its `Renderer`; the rest are capability rasterisers),
    # and its parity with the desktop canvas run with every feature on,
    # where the workspace's run has only the always-carried commands.
    # Fifteen since M98/T98.33: non-finite values, odd values against the
    # desktop, and an edge at 1e9 against one at 4,000. Sixteen since
    # M100/T100.24: a short coverage slice draws what it covers.
    cargo check -p fulgurite-device --target thumbv7em-none-eabihf
    cargo clippy -p fulgurite-device --target thumbv7em-none-eabihf -- -D warnings
    cargo clippy -p fulgurite-device --target thumbv7em-none-eabihf --all-features -- -D warnings
    out=$(cargo test -q -p fulgurite-device --all-features --test parity 2>&1) || { echo "$out"; exit 1; }; echo "$out" | grep -q '^test result: ok. 16 passed' || { echo "$out"; echo "thumb: FAIL -- the device canvas's parity did not run its sixteen tests"; exit 1; }
    # M100/T100.10: a closed deep clip scope on a band, the list path behind
    # `alloc` (re-derived, exact) and the streaming path's boot refusal.
    out=$(cargo test -q -p fulgurite-device --all-features --test deep_clip 2>&1) || { echo "$out"; exit 1; }; echo "$out" | grep -q '^test result: ok. 2 passed' || { echo "$out"; echo "thumb: FAIL -- the device canvas's deep-clip test did not run its two tests"; exit 1; }
    # The linked-firmware gates (.bss statics, .text ceiling and headline)
    # moved to `firmware`, in `test` (M43/T43.13). The flash ceiling
    # docs/results-embedded.md stated on 2026-09-05 went unchecked until
    # 2026-09-10, by which point the doc was 9.4% below reality; under
    # `check` alone, a merge left its headline 1.14% stale in 2026-09.

# M91/T91.8 (R-core-data-8): `wire::decode`'s range checks on a 32-bit
# `usize`, where `at + len` can overflow -- which a 64-bit host cannot
# show, so the core's wire tests run on i686, debug and release. The musl
# target links with rust-lld and its own crt objects, so no 32-bit C
# toolchain is needed. Each build must report its two range checks at
# 32 bits, or the leg tested a 64-bit build and proved nothing.
wire32:
    #!/usr/bin/env bash
    set -euo pipefail
    export CARGO_TARGET_I686_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
    export CARGO_TARGET_I686_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C linker-flavor=ld.lld"
    for m in debug release; do
        flag=""; [ "$m" = release ] && flag=--release
        out=$(./scripts/tests_ran.sh cargo test -q $flag -p fulgurite --lib --target i686-unknown-linux-musl wire:: -- --nocapture 2>&1) \
            || { echo "$out"; echo "wire32: the $m build failed" >&2; exit 1; }
        echo "$out" | grep -E "usize|test result" | sed "s/^/$m: /"
        n=$(echo "$out" | grep -c "usize 32 bits" || true)
        [ "$n" -eq 2 ] || { echo "wire32: $m: $n of 2 range checks ran on a 32-bit usize" >&2; exit 1; }
    done

# M92/T92.48 (R-g-robust-7): a byte length `w * h * 4` wraps in a 32-bit
# `usize` at 2^30 pixels, and a wrapped length is a small number a short
# slice equals. The image store's and the canvas's checks, run where the
# wrap exists: the shell's `tests/index_width.rs` on i686, debug and
# release (a debug build panics at the overflow, a release build wraps,
# and both were wrong). Four of its tests print the width they ran at; a
# leg with fewer at 32 bits tested a 64-bit build. wire32's setup.
index32:
    #!/usr/bin/env bash
    set -euo pipefail
    export CARGO_TARGET_I686_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
    export CARGO_TARGET_I686_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C linker-flavor=ld.lld"
    for m in debug release; do
        flag=""; [ "$m" = release ] && flag=--release
        out=$(cargo test -q $flag -p fulgurite-shell --target i686-unknown-linux-musl --test index_width -- --nocapture --test-threads=1 2>&1) \
            || { echo "$out"; echo "index32: the $m build failed" >&2; exit 1; }
        echo "$out" | grep -E "^\.?usize|->|drew|test result" | sed "s/^/$m: /"
        n=$(echo "$out" | grep -c "usize 32 bits" || true)
        [ "$n" -eq 4 ] || { echo "index32: $m: $n of 4 length checks ran on a 32-bit usize" >&2; exit 1; }
    done

# The embedded stack, MEASURED (M52/T52.6, R11-F3): fixtures/embedded's
# `fwq` runs under qemu (mps2-an386), paints the stack, and reports what a
# frame, a keystroke and a bound update used. Calibrated against a known
# 2,000 B local first; every call on the gated `size` profile <= 4,096 B;
# the model `tree_stack_bytes` must bound every frame on it, over twelve
# shapes swept to depth 16 (M98/T98.24). Exits 77 without
# qemu-system-arm, which counts as not run (docs/plan-gate-hygiene.md §2.2).

# The embedded stack under qemu: calibrated, each call on the gated profile <= 4 KB.
stack:
    ./scripts/check_stack.sh

# Line coverage, as an artifact to read -- not a threshold. A workspace
# percentage is dominated by whether the fixtures ran, not by core quality;
# the number worth watching is crates/fulgurite/src.

# Line coverage as an artifact, no threshold.
coverage:
    cargo llvm-cov --workspace --lcov --output-path target/lcov.info
    cargo llvm-cov --workspace --summary-only

# ---------------------------------------------------------------------------
# Manual: machine-dependent or broken tooling. Never in the gate.
# ---------------------------------------------------------------------------

# Benchmarks (release). Numbers are not portable: the reference machine is an
# i9-13900KF, governor `powersave`, turbo on. CI runs these for exit code and
# compile coverage only and archives the output; nothing asserts on the times.

# Benchmarks (release). Machine-dependent: never a gate.
bench:
    cargo run --release -p benches --bin crossover
    cargo run --release -p benches --bin fusion
    cargo run --release -p benches --bin repeater
    cargo run --release -p benches --bin bindings
    cargo run --release -p benches --bin agent
    cargo run --release -p benches --bin cascade
    cargo run --release -p benches --bin grid

# M29's spreadsheet fixture: the shape assertions T29.0 built and the
# three-arm probe T29.1 measured. **A recipe because the gates live in
# its `fn main`** — until this existed they had been shown to fail once,
# by hand, and nothing re-ran them
# (`docs/results-damage-precision.md`).
# Arguments reach the binary: `just grid --shaping complex --content shaped`
# is K81b's arm (M81/T81.8; `--content latin` its accept direction), and a
# `complex` run builds with the benches `shaping` feature.
grid *args:
    #!/usr/bin/env bash
    set -euo pipefail
    case " {{args}} " in *" complex "*) features="--features shaping";; *) features="";; esac
    cargo run --release -p benches $features --bin grid -- {{args}}

# Step 1 firewall regression experiment (its own generated workspace).
firewall:
    python3 scripts/gen_firewall.py
    ./scripts/measure_firewall.sh

# Whole-core UB check. Kept for the day the tooling works again; see
# docs/verification-notes.md.

# Whole-core UB check under miri (tooling currently broken).
miri:
    cargo +nightly miri run -p miri-smoke

# M49/T49.3: fulgurite-reload's raw-pointer code under miri. Works where
# `miri` does not: the fixture has no dependencies and no build script, and
# includes the reload crate's raw.rs and panic.rs by path.
# In `just ci` (M43/T43.13); a machine without nightly miri skips (77).
miri-reload:
    ./scripts/probe.sh miri
    cargo +nightly miri run -p miri-reload

# Individual fixtures, for when you want just one.

# Release-shaped whole-core smoke run (no asserts; crash-only).
smoke:
    cargo run -p miri-smoke
# Run an example in a window — `just example glass`.
#
# Every directory under `examples/` is a package of the same name, so the
# name you pass is the directory you see. `just examples` lists them.
#
# Anything after the name goes to the binary, so the headless modes work
# too: `just example glass --shot frame.ppm 120 30`, or
# `just example counter-window --drive`.
#
# **Release, unlike the recipes below it.** These are demos somebody
# looks at and scrolls, and the software rasteriser is the thing being
# looked at -- `examples/glass` re-blurs its panel on every frame that
# moves (`docs/results-glass.md`). Plain `cargo run -p glass` is the
# debug build if you want one.
example name *args:
    @test -d examples/{{ name }} || { echo "no such example: {{ name }}" >&2; echo "try one of:" >&2; ls examples >&2; exit 1; }
    cargo run --release -p {{ name }} -- {{ args }}

# The glass home screen, and what it costs on both backends.
#
# Built `--features gpu`, which is the point: twenty-six backdrop filters
# at 1290x2796 is 153 ms on the software canvas and 2.1 ms on a GPU
# (docs/results-glass.md §0h). It also prints the damage the scene
# reports, which is `All` -- past MAX_DEPS every frame is a full redraw,
# and this example is deliberately past it.
glasswall-bench:
    cargo run --release -p glasswall --features gpu -- --bench

# Every built-in widget, one at a time — the showcase (docs/plan-widgets-gallery.md).
showcase:
    cargo run --release -p showcase

# Drive the showcase's live window over the agent socket (M23/T23.1c).
#
# The endpoint has existed since M15 and had no transport out of `run`;
# Every widget, every action it accepts, driven against the live window
# under BOTH invalidation strategies (M27/T27.3). `just widget-drive
# Switch` drives one. Needs a display; skips without one.
widget-drive name="":
    ./scripts/widget_drive.sh {{ name }}

# this is the gate that it does now. Needs a display; skips without one.
agent-drive:
    ./scripts/agent_drive.sh

# M28/T28.12: drive examples/tasks-demo through the agent endpoint --
# spawn, batch, chain, cancel and subscribe -- under BOTH invalidation
# strategies, asserting each action landed AND its consequence. Needs a
# display; skips without one.
tasks-drive:
    ./scripts/tasks_drive.sh

# M28/T28.1: a completion posted by a worker wakes an idle window. The
# fixture owns its own deadline and asserts itself, because the failure
# it catches is "no wake ever arrives" — which under `cargo test` would
# hang rather than fail. Needs a display; skips without one.
wake-gate:
    ./scripts/wake_gate.sh

# What `just example` accepts.
examples:
    @ls examples

# The tally in a window: click the buttons, or press up/down.
tally:
    cargo run -p counter-window

# One frame of the tally to a viewable image, at a given count --
# `FULGURITE_SHOT`, the window crate's, from the program the window runs.
tally-frame count="7":
    FULGURITE_SHOT=target/tally.ppm cargo run -p counter-window --features fulgurite-winit/test-hooks -- {{ count }}

# Drive the tally through the agent surface and assert — rung 2 of the
# verification ladder, above a screenshot. Then the same session through
# the harness (M12/T12.1).
tally-drive:
    cargo run -p counter-window -- --drive
    cargo run -p counter-window -- --drive2

# The counter, rendered headlessly to a viewable frame.
counter:
    cargo run -p counter -- counter.ppm
# Compile-time budget for the const table check: 3,711 nodes must build
# in well under 5 s **of CPU time**. A budget, not a comparison — the
# failure mode is a hard rustc limit (docs/results-const-eval.md).
#
# **A clean, non-incremental build every run** (M43/T43.5): `cargo clean
# -p const-budget` in its own target directory, CARGO_INCREMENTAL=0. The
# old recipe touched main.rs and timed an INCREMENTAL rebuild, which
# reuses the last build's const-eval: a quadratic went red on the first
# run and green on every rerun (R11-F5). The fixture must use `wid_index!`
# so `count_wid` is evaluated at all; the grep below holds it to that.
#
# **CPU time, not the wall clock** (M95/T95.14, R-i-embedded-4; the owner's
# Q5 and rule of 2026-11-21): the build's user + system time, as wait4
# reports it for cargo and the rustc it waited for (`/usr/bin/time`), is
# the verdict, and `ulimit -t` stops a process past the bound plus a
# second of CPU. Until T95.14 both were wall-clock (`date`, `timeout 6`),
# and pinned to two cores beside sixteen busy loops the unchanged fixture
# read "stopped at 6033 ms, over the 5000 ms budget"; its CPU time there
# was 0.95 s against 0.60 quiet (docs/results-load-independence.md). The
# `timeout` left is a hang ceiling, not a verdict.
const-budget:
    #!/usr/bin/env bash
    set -euo pipefail
    src=fixtures/const-budget/src/main.rs
    uses=$(grep -c 'wid_index!(' "$src" || true)
    if [ "$uses" -lt 1 ]; then
        echo "const-budget: $src uses no wid_index!, so count_wid is never evaluated" >&2
        exit 1
    fi
    export CARGO_TARGET_DIR=target/const-budget CARGO_INCREMENTAL=0
    # C: awk reads `0.49` as 0 under a decimal-comma locale (nb_NO here),
    # which read every build as 0 ms of CPU.
    export LC_ALL=C
    # Its dependencies, untimed (the same default features the fixture
    # asks for, so the timed build reuses them); then only the fixture.
    cargo build -q -p fulgurite -p fulgurite-widgets
    cargo clean -q -p const-budget
    cpu=$(mktemp); trap 'rm -f "$cpu"' EXIT
    # `ulimit -t 6`: a process past six CPU seconds is stopped, so a
    # planted quadratic does not run on for minutes (selftest-slow builds
    # it six times; docs/results-ci-time.md, "selftest-slow"). The wall
    # ceiling only catches a hang.
    rc=0
    ( ulimit -t 6; exec timeout --kill-after=10 600 /usr/bin/time -o "$cpu" -f '%U %S' cargo build -q -p const-budget ) || rc=$?
    ms=$(awk 'END { if (NF >= 2) printf "%d", ($(NF-1) + $NF) * 1000; else print -1 }' "$cpu")
    if [ "$ms" -lt 0 ] || [ "$rc" = 124 ] || [ "$rc" = 137 ]; then
        echo "const-budget: the build was stopped (exit $rc) before it reported its CPU time${ms:+ ($(tail -1 "$cpu"))} -- over the 5000 ms budget or hung; see docs/results-const-eval.md" >&2
        exit 1
    fi
    if [ "$rc" != 0 ] && [ "$ms" -ge 5000 ]; then
        echo "const-budget: stopped at ${ms} ms of CPU, over the 5000 ms budget -- see docs/results-const-eval.md" >&2
        exit 1
    fi
    [ "$rc" = 0 ] || exit "$rc"
    echo "const-budget: ${ms} ms of CPU for 3711 nodes (user + system, non-incremental, bound 5000; wid_index uses: $uses)"
    if [ "$ms" -gt 5000 ]; then
        echo "over the 5000 ms budget — see docs/results-const-eval.md" >&2
        exit 1
    fi
    "$CARGO_TARGET_DIR"/debug/const-budget

# The two backends compared through a real window — the half a headless
# test cannot see, because "rendered" and "shown" are different claims.
# This project has been caught by that gap before: the first partial
# redraw skipped the present and left another window's pixels on screen.
# Needs a display, an adapter and `xwd`; skips when any is missing.
# Manual rather than in `check`, because it builds the whole wgpu stack
# in release and opens two windows.

# Render one window on both backends and diff the pixels (docs/results-gpu.md).
gpu-parity:
    ./scripts/gpu_parity.sh

# M53/T53.0/T53.4 (R7-F6): 200 real pointer motions over a still region of
# the showcase present at most 2 frames, under both strategies; crossing a
# button's edge presents exactly one, and an expose still repaints. Needs a
# display and python3-xlib.
# M91/T91.41 (R-winit-5, D7): the showcase's Spinner presents about once
# per display interval on the software backend -- softbuffer is not vsynced,
# and a presented animating frame asked for the next at once. A GPU leg is
# the accept leg where an adapter exists. Each leg runs a showcase built
# with that one backend, and a third checks that the GPU-only build asked
# for the software canvas exits with `run`'s error (M92/T92.22).
present-rate:
    ./scripts/present_rate.sh

motion-present:
    ./scripts/motion_present.sh

# M95/T95.23 and T95.24 (docs/results-costs-m95d.md): X roundtrips per
# frame and presents per resize, counted on the window's own X connection
# through a pass-through proxy. On the display already set (the reference
# is the private Xephyr :73); a measurement, not in `just ci`.
resize-cost:
    ./scripts/resize_cost.sh

# M47/T47.8: the Idle section of docs/results-frame-cost.md -- frames,
# wakes, context switches and threads of a still window and of one with a
# 120 ms timer, over SECONDS; and (M89/T89.6) examples/daemon with no
# window, idle and ticking, judged against K89d. Needs a display (run it on
# a private one).
idle-count seconds="60":
    ./scripts/idle_count.sh {{ seconds }}

# M47/T47.7 (R15-F6): examples/glasswall's images survive a suspend and
# resume round trip (a debug-only FULGURITE_TEST_RESUME hook runs it), on the
# software and GPU backends, screenshot before and after. Needs a display.
resume-drive:
    ./scripts/resume_drive.sh

# M92/T92.80 (R-g-gpu-2): a GPU device lost under a running window moves
# every window on it to the software canvas -- examples/two-windows on the
# GPU with the debug fault switch FULGURITE_GPU_LOSE_AFTER, read back with
# xwd -- and a GPU-only build returns `RunError::DeviceLost`. Needs a
# display and an adapter (lavapipe will do).
device-lost:
    ./scripts/device_lost.sh

# M89b/T89.9: what each window costs resident -- examples/two-windows,
# release, VmRSS with one window and with two, median of three launches
# (docs/results-gpu.md §5's method), on the GPU and the software canvas.
# K89b reads the second GPU window's delta. Needs a display with an adapter.
windows-rss:
    ./scripts/windows_rss.sh

# M92/T92.47 (R-g-raster-3, R-g-mem-7): what a software window's retained
# canvas costs resident -- the tally, resized to WxH, its private and
# shared memory read from smaps before and after. A record, not a gate;
# the figures are in docs/results-frame-cost.md. Needs a display.
window-canvas-rss w="1920" h="1080":
    #!/usr/bin/env bash
    set -euo pipefail
    LAUNCH="python3 scripts/live/launch.py --script window-canvas-rss"
    $LAUNCH --display-only || exit $?
    cargo build -q -p counter-window
    exec $LAUNCH --exe target/debug/counter-window --stop quit \
        --expect-strategy Boundaries --expect-features "" \
        -- python3 scripts/window_canvas_rss.py {pid} {{ w }} {{ h }}

# M83/T83.7: examples/shader -- an animated WGSL plasma in a `ShaderView`
# behind a `Glass` card -- live: the fallback on the software canvas and
# the plasma on the GPU (read back with `xwd`), 0 px changed outside the
# view and the card under both strategies, the plasma kept across a
# FULGURITE_TEST_RESUME round trip, and a refused shader drawing its fallback
# with the window up. Needs a display, `xwd` and an adapter.
shader-drive:
    ./scripts/shader_drive.sh

# **`--locked` on every benches-competitive build** (M43/T43.12): its
# lock went stale at M30 and every recipe that built there rewrote the
# committed file, `just test` included. `check_locks.sh` in `static` now
# refuses a stale lock, and these refuse to write one.

# The comparison with other frameworks, measured at the commit checked
# out and written into docs/results-competitive.md §8 with its SHA and the
# date (M92/T92.1, R-g-critic-1; benches-competitive/compare.sh has the
# method). Under the bench lock; it waits for a quiet machine. Needs
# DISPLAY, and takes about an hour. `just compare measure` measures and
# writes nothing; `just compare write` re-renders the last measurement.
compare *args:
    ./scripts/bench_lock.sh ./benches-competitive/compare.sh {{ args }}

# The comparison harness's own gate (M92/T92.1), in `check-extra`: every
# arm is built and run once at N=100 with BOTH Lumen paths pointing at an
# empty directory, which is what a clone of this repository alone has.
# Every non-Lumen arm must print a number; each Lumen arm must skip by
# name; and the resource report must list the same split. Until this
# existed a machine without the Lumen checkout got FAILED rows, and no
# step would have said so. Needs DISPLAY (GTK realizes a window): 77
# without one. The first run compiles iced, masonry, vello, egui, Xilem
# and Slint.
compare-smoke:
    #!/usr/bin/env bash
    set -uo pipefail
    tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
    mkdir "$tmp/empty"
    SIB="$tmp/empty" ./benches-competitive/competitors.sh smoke || exit $?
    # resources.sh reads the same two things: the method script, now
    # vendored, and LUMEN_ROOT. Its arm table is printed, not run.
    out=$(LUMEN_ROOT="$tmp/empty" ./benches-competitive/resources.sh --out "$tmp/out" --list) || exit 1
    lumen=$(grep -c '^lumen' <<<"$out"); skipped=$(grep -c '^lumen.*SKIP: no Lumen checkout' <<<"$out")
    stray=$(grep -v '^lumen' <<<"$out" | grep -c -e 'SKIP: no Lumen' -e '/Lumen/')
    echo "compare-smoke: resources.sh --list: $skipped of $lumen lumen rows skip by name; $stray other rows mention Lumen (bound 0)"
    [ "$lumen" -gt 0 ] && [ "$skipped" -eq "$lumen" ] && [ "$stray" -eq 0 ]

# The embedded comparison (M92/T92.49, R-g-critic-1's embedded half; D5,
# D16): fulgurite's `firmware_partial` against LVGL v9.6.0 drawing the
# same scene in the same face, both for thumbv7em and run under qemu on
# the board `just stack` uses -- flash, RAM, stack and pixels sent per
# change, written into docs/results-competitive.md §9 with the SHA and the
# date. LVGL is vendored (benches-competitive/lvgl/vendor.sh pins it), so
# nothing is fetched. Sizes and counts only: no timing, so no bench lock.
compare-embedded:
    ./benches-competitive/lvgl/run.sh

# The same, asserting and writing nothing: in `check-extra`, so the arm
# cannot rot. Fails if a vendored file is not upstream's, if the two
# panels stop drawing the same scene (stray ink, each way), or if the
# device and the host builds of the LVGL scene disagree. 77 without
# arm-none-eabi-gcc, qemu or the thumb target (scripts/probe.sh).
compare-embedded-smoke:
    ./benches-competitive/lvgl/run.sh smoke

# Both backends over a resolution sweep — the table in docs/results-gpu.md.
# `--bin` is required: the package gained a second binary (`bands`,
# M16/T16 threading) and `cargo run -p` then refuses as ambiguous. This
# recipe was broken from that day until 2026-09-22, which is how long it
# had been since anyone ran it.
raster-sweep:
    cd benches-competitive && cargo run --locked --release -p raster-scaling --bin raster-scaling

# Our software rasteriser against Vello's — docs/results-vello.md.
#
# The only arm in benches-competitive that rasterises on both sides:
# every other one stops at a display list, so none of them measure the
# renderer at all. `vello_cpu`'s thread count is a runtime setting, so
# one build sweeps it; ours is a cargo feature, so the recipe builds
# twice. Both frames are checked against each other every run — see the
# three bounds in the arm.
vello f="simd,threads" threads="16":
    cd benches-competitive && VELLO_THREADS={{ threads }} cargo run --locked --release -p vello-cpu-arm --features "{{ f }}"

# Every stage of one frame, separately, over N x workload x retention.
#
# The frame arm reports four cumulative numbers because that is what is
# comparable with Qt and GTK; this one answers "which stage is it" —
# dispatch, update, layout, place, paint, damage, software raster, blit,
# and the GPU raster beside them. It prints the sum of the stages and an
# independently-measured whole frame so the accounting is checkable.
#
# Args: N list, iterations, warm-ups. FULGURITE_NO_GPU=1 drops the GPU stage.

# Per-stage cost of one frame over N x workload x retention.
stages ns="100,1000,3000,10000" iters="200" warm="20":
    cd benches-competitive && cargo run --locked --release -q -p fulgurite-stages -- {{ ns }} {{ iters }} {{ warm }}

# The Step 4 dylib swap demo; exit code is the verdict.
hot-demo:
    ./scripts/hot_reload_demo.sh

# M37/T37.0: a hot library built with a different feature set is refused by
# name, and one built the same way is accepted -- two real builds.
abi-stamp:
    ./scripts/abi_stamp.sh

# M37/T37.1: a window library swapped v1 -> v2 headlessly; the swapped
# frame equals v2 run from the start, byte for byte.
window-reload-demo:
    ./scripts/window_reload_demo.sh

# M37/T37.4: a live window that reloads itself -- edits a COPY of
# fixtures/hot-window with sed and drives it over the agent: new text with
# the old count, a failed build kept out, a panic shown and cleared by the
# next swap. Since M81/T81.4 also a swap to `Shaping::Complex` under both
# strategies, and the edited source launched as a static window. Since
# M83/T83.8 two GPU legs too: an edit to the copy's WGSL reaches the running
# window with the swap, and the error bar leaves the shader's pixels alone.
# Since M89/T89.7 a `windows` leg under both strategies (the panel opened
# before and after a swap, every window swapped or none) and a `daemon`
# leg (a windowless daemon swaps on the build's arrival).
# Needs a display, and for the GPU legs `xwd` and an adapter.
hot-window-drive:
    ./scripts/hot_window_drive.sh

# M102/T102.16 (docs/plan-reload-hardening.md T49.12, R4-F2): reload latency
# on a real application -- a hot window of examples/showcase's copy, eight
# edits of one visible string, each edit->swap printed with the profile, the
# library's size and the load average; fails when the median exceeds 2.0 s.
# Built in the root's `[profile.hot]` (HOT_WINDOW_LATENCY_PROFILE=release
# measures plain release; docs/step4-hot-reload.md, "On a real application").
# A measurement recipe, not a gate: a wall-clock bound, so `just ci` does
# not run it. Needs a display.
hot-latency:
    HOT_WINDOW_LEGS=showcase ./scripts/hot_window_drive.sh

# M49/T49.0 (R5-F8): an application deriving `Reloadable` builds without
# hot reload and carries none of it; with `hot`, it does.
reload-gating:
    ./scripts/reload_gating.sh

# The tally window with the agent endpoint on 127.0.0.1:9230, the
# program's address (set FULGURITE_AGENT_ADDR to another). The endpoint is
# the example's `agent` feature, and a run serves it only when
# FULGURITE_AGENT_ADDR is set (M92/T92.95), so this sets it. Drive it with
# scripts/agent_client.py — see .claude/skills/verifying-apps/SKILL.md,
# rung 4.
run-agent:
    FULGURITE_AGENT_ADDR="${FULGURITE_AGENT_ADDR:-default}" cargo run -p counter-window --features agent

# The tally with the platform screen-reader adapter (T7.5). Default-off:
# on Linux it pulls accesskit_unix and a D-Bus/async stack
# (docs/plan-architecture-v2.md, T7.5, has the measured count), and
# `just test` builds this example every run.
tally-a11y:
    cargo run -p counter-window --features a11y

# M54/T54.0: the platform accessibility bus (AT-SPI), walked for a
# screen reader's view of a window and compared with the agent's. Needs a
# display and AT-SPI; exits 77 without either. In `check` through `live`.
a11y-drive:
    ./scripts/a11y_drive.sh

# M54/T54.2: §2.3's kill rule, measured -- CPU per idle redraw of the
# showcase with and without the window crate's `a11y`, eight runs a side,
# under the bench lock (docs/results-a11y-platform.md). Manual.
a11y-cost:
    #!/usr/bin/env bash
    set -euo pipefail
    sed_off='s|features = \["a11y"\]|features = []|'
    cargo build -q --release -p showcase --features agent
    cp target/release/showcase target/showcase-a11y
    cp examples/showcase/Cargo.toml target/showcase.toml.bak
    sed -i "$sed_off" examples/showcase/Cargo.toml
    trap 'cp target/showcase.toml.bak examples/showcase/Cargo.toml' EXIT
    cargo build -q --release -p showcase --features agent
    cp target/release/showcase target/showcase-plain
    uptime
    . scripts/drive_window.sh  # its windows on the monitor the user is not reading
    ./scripts/bench_lock.sh python3 scripts/a11y_cost.py target/showcase-plain target/showcase-a11y
    uptime

# M92/T92.24: the platforms nothing here can run, type-checked. `cargo
# check` of the core, the widgets, the shell and the window crate (no
# defaults, defaults, every feature of its manifest alone, all of them)
# for one Windows target, one Apple desktop target, iOS and Android: one
# line a row, and a count beside its bound. It links and runs nothing. A
# row whose build script cannot run for a target is a skip (exit 77)
# unless scripts/cross-check.allow lists it by name. In `check-extra`.
cross-check:
    ./scripts/cross_check.sh

# The two phone targets of `cross-check` (M54/T54.0 was Android alone, by
# hand; M92/T92.24 put it in the tier and added iOS).
mobile-check:
    ./scripts/cross_check.sh aarch64-linux-android aarch64-apple-ios

# M92/T92.100 (R-g-close-62): clippy on every target of the crates an
# Android build compiles, for one Android triple, warnings denied. A test
# target is its own crate root, so an allow at a library's root does not
# reach a test's `thread_local!` there; this is the line that sees the next
# one. The window crate needs an activity feature on Android, or
# android-activity itself does not build. In `check-extra`.
mobile-clippy:
    cargo clippy --keep-going -p fulgurite -p fulgurite-shell -p fulgurite-lss -p fulgurite-widgets -p fulgurite-wgpu -p fulgurite-winit --features fulgurite-winit/android-native-activity --target aarch64-linux-android --all-targets -- -D warnings

# M92/T92.50 (R-g-mob-1): the window on Android. examples/mobile packaged
# with `cargo apk`, an emulator of its own booted headless, and the window
# driven through the agent over `adb forward`: the endpoint's OS and pid,
# the first frame, a real tap, and text typed by the platform's input. It
# resolves the SDK itself and exits 77 without the SDK, the image,
# /dev/kvm or cargo-apk. In `check` through `live`.
mobile-drive:
    ./scripts/mobile_drive.sh

# A window drawn by a program's own renderer (M92/T92.46, R-g-trait-12):
# fixtures/renderer-seam, whose `Program::renderer_with` names a renderer
# written against `Renderer` and `Raster` alone. Its first frame against
# the same renderer's headless one, and a click's partial redraw against a
# full repaint. Needs a display. In `check` through `live`.
renderer-seam:
    ./scripts/renderer_seam.sh

# Every live check against a fresh window (scripts/ui_check.py is the list
# — do not restate it here, it drifted to six once already). Rung 4's gate;
# needs a display. In `check` through `live`.
live-gate:
    ./scripts/live_gate.sh

# Per-stage cost of one tally frame, headless, median of 50. The numbers
# belong in docs/results-frame-cost.md. `FULGURITE_PROFILE` is the window
# crate's (M60/T60.4); the damaged frame is a click on `#inc`.
profile:
    FULGURITE_SHOT=target/tally.ppm FULGURITE_PROFILE=1 FULGURITE_PROFILE_CLICK=inc cargo run -q -p counter-window --features fulgurite-winit/test-hooks -- 12

# The frame a popup opens on, damaged area against the window's
# (M26/T26.0). `profile` above is fixed to the tally and takes no
# arguments, so M26/T26.11 — a command-count change answering
# `Damage::All` — had no arm to be judged on.
profile-showcase:
    cargo run --release -q -p showcase -- --profile

# The same frame with the rasteriser's SIMD path on (M17/T17.1).
profile-simd:
    FULGURITE_SHOT=target/tally.ppm FULGURITE_PROFILE=1 FULGURITE_PROFILE_CLICK=inc cargo run -q -p counter-window --features simd,fulgurite-winit/test-hooks -- 12

# And with band-parallel rasterisation as well (M17/T17.4).
profile-threads:
    FULGURITE_SHOT=target/tally.ppm FULGURITE_PROFILE=1 FULGURITE_PROFILE_CLICK=inc cargo run -q -p counter-window --features simd,threads,fulgurite-winit/test-hooks -- 12

# ---------------------------------------------------------------------------
# The book
# ---------------------------------------------------------------------------

# `book/` is an mdBook. It lives in this repo because AGENT.md's
# doc-currency rule requires prose to move in the SAME COMMIT as the
# behaviour, which a second repository makes structurally impossible --
# and because both mechanisms below need one checkout.
#
# The split between here and `static`: check_book_includes.sh is pure
# bash and runs on every commit; these two need mdbook installed
# (`cargo binstall mdbook`) and a build, so they run pre-push.

# Build the book and compile every snippet in it.
book: book-deps
    ./scripts/build_book.sh

# The rlibs the book's snippets link against, in their own target dir.
# NOT target/debug/deps: that holds thousands of files and a dozen
# differently featured libfulgurite-*.rlib, and rustdoc refuses an
# ambiguous search path (E0464). This one holds exactly one of each.
#
# The wipe is not laziness. Cargo never deletes a superseded artifact, so
# building `-p counter` and later `-p counter -p minimal` -- different
# feature unification, different hash -- leaves BOTH rlibs here, and the
# book then fails to compile with an error that names neither the cause
# nor the fix. Eight seconds of rebuild buys a directory whose contents
# are a function of this line alone.
book-deps:
    rm -rf target/book
    cargo build -q -p counter -p minimal -p hot-window --target-dir target/book

# Read it locally, rebuilding on save.
book-serve: book-deps
    mdbook serve book --open

# M35/T35.0: does compiling `observe` in stop a row widget being inlined
# into its List/Repeat loop? The symbol table answers (docs/plan-observe-cost.md).
# `--aa` builds plain twice (must pass); `--clock` adds the frame arm's clock.
observe-inlining *args:
    ./scripts/check_observe_inlining.sh {{ args }}

# M89 (docs/plan-windows.md): more than one window through ONE agent port,
# phase by phase (scripts/windows_drive.py). T89.2's phase 1 addresses
# counter-window's one window by key under both strategies; phases 2-4 drive
# examples/two-windows: open and close (T89.3), posts between windows (T89.4)
# and per-window answers (T89.5); phase 5 drives examples/daemon, a program
# with no window (T89.6). Needs a display.
windows-drive:
    ./scripts/windows_drive.sh

# M36/T36.3: a panic in a live window shows where it happened and the
# window survives it, under both strategies (--release WITH `reload`);
# and a release build WITHOUT `reload` must still die. Needs a display.
panic-drive:
    ./scripts/panic_drive.sh

# M90/T90.7 (docs/plan-desktop-integration.md): examples/tray, a daemon
# whose only surface is a Linux tray item, driven through the OS path --
# the StatusNotifierWatcher's registry and the item's dbusmenu over D-Bus
# (`gdbus`, a prerequisite) -- under both strategies. `--private-bus` runs
# it in `dbus-run-session` with a stand-in watcher, so the item never shows
# in the user's own panel. Needs a display, a session bus and a watcher.
tray-drive *args:
    ./scripts/tray_drive.sh {{ args }}
