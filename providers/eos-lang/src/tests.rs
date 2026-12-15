use wb_core::{RuntimeSession, ShapeKind, StepStatus};

use crate::{Dialect, Eos2dSession};

fn run(src: &str, d: Dialect, steps: usize) -> wb_core::SessionState {
    let mut s = Eos2dSession::new(d.id(), d, src);
    s.step(steps)
}

fn finished(src: &str, d: Dialect) -> wb_core::SessionState {
    let st = run(src, d, 100_000);
    assert_eq!(st.status, StepStatus::Finished, "{:?} {:?}", st.status, st.diagnostics);
    st
}

fn obj<'a>(st: &'a wb_core::SessionState, name: &str) -> &'a wb_core::ObjectSnapshot {
    st.objects.iter().find(|o| o.name == name).unwrap_or_else(|| panic!("kein Objekt {}", name))
}

fn prop(o: &wb_core::ObjectSnapshot, k: &str) -> String {
    o.properties.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap_or_default()
}

#[test]
fn car_moves_right() {
    let st = finished(
        "r:RECHTECK\nvr:KREIS\nr.links := -50\nr.rechts := 30\nvr.mittex := 10\nwiederhole 20 mal\n r.verschieben(1,0)\n vr.verschieben(1,0)\n*wiederhole",
        Dialect::Eos1,
    );
    assert_eq!(prop(obj(&st, "r"), "links"), "-30");
    assert_eq!(prop(obj(&st, "vr"), "links"), "20");
    assert_eq!(st.scene.nodes.len(), 2);
}

#[test]
fn methods_with_var_params_and_hoisting() {
    let st = finished(
        "k,l:Integer\nl := 20\nk := 10\nadd(k,l)\nmethode add(var i:integer; j:integer)\n i := i + j\n j := 0\nende",
        Dialect::Eos1,
    );
    assert_eq!(prop(obj(&st, "k"), "wert"), "30");
    assert_eq!(prop(obj(&st, "l"), "wert"), "20");
}

#[test]
fn function_result_in_expression() {
    let st = finished(
        "x:Integer\nx := 0\nwenn nicht pruefe(3) dann x := 1 *wenn\nwenn pruefe(10) dann x := x + 10 *wenn\nmethode pruefe(n: integer):Boolean\n wenn n > 5 dann ergebnis = wahr sonst ergebnis = falsch *wenn\n*methode",
        Dialect::Eos2,
    );
    assert_eq!(prop(obj(&st, "x"), "wert"), "11");
}

#[test]
fn recursion_and_turtle() {
    let st = finished(
        "t:Turtle\nbaum(3,10)\nmethode baum(n:integer, l:real)\n t.vor(l)\n wenn n > 0 dann\n  t.linksdrehen(30)\n  baum(n-1, l/2)\n  t.rechtsdrehen(60)\n  baum(n-1, l/2)\n  t.linksdrehen(30)\n *wenn\n t.stiftAuf()\n t.zurück(l)\n t.stiftAb()\n*methode",
        Dialect::Eos2,
    );
    match &st.scene.nodes[0].kind {
        ShapeKind::Turtle { strokes, .. } => assert_eq!(strokes.len(), 15),
        other => panic!("{:?}", other),
    }
}

#[test]
fn with_block_uses_target() {
    let st = finished("r:RECHTECK\nfür r\n rechtsSetzen(30)\n linksSetzen(-40)\n verschieben(10,0)\n*für", Dialect::Eos1);
    assert_eq!(prop(obj(&st, "r"), "links"), "-30");
    assert_eq!(prop(obj(&st, "r"), "rechts"), "40");
}

#[test]
fn infinite_loop_pauses_and_resumes() {
    let mut s = Eos2dSession::new("eos2", Dialect::Eos2, "k:Kreis\nwiederhole immer\n k.verschieben(1,0)\n*wiederhole");
    let a = s.step(50);
    assert_eq!(a.status, StepStatus::Running);
    assert!(a.steps_executed >= 50);
    let b = s.step(50);
    assert_eq!(b.status, StepStatus::Running);
    assert!(b.steps_executed >= a.steps_executed + 50);
    assert!(b.current_line.is_some());
}

#[test]
fn runtime_errors_carry_a_line() {
    let st = run("r:Rechteck\n\nr.fliegen()", Dialect::Eos2, 100);
    assert!(matches!(st.status, StepStatus::Error(_)));
    assert_eq!(st.current_line, Some(3));
    let st = run("x:Integer\nx := 1 / 0", Dialect::Eos2, 100);
    assert!(matches!(st.status, StepStatus::Error(ref m) if m.contains("null")));
}

#[test]
fn runaway_recursion_is_stopped() {
    let st = run("loop()\nmethode loop()\n loop()\n*methode", Dialect::Eos2, 100_000);
    assert!(matches!(st.status, StepStatus::Error(ref m) if m.contains("Rekursion")));
}

#[test]
fn syntax_error_gives_error_state() {
    let st = run("wenn a dann", Dialect::Eos2, 10);
    assert!(matches!(st.status, StepStatus::Error(_)));
    assert!(!st.diagnostics.is_empty());
}

#[test]
fn fenster_is_builtin_only_after_eos1() {
    let ok = run("fenster.name := 'Hallo'", Dialect::Eos2, 10);
    assert_eq!(ok.status, StepStatus::Finished);
    assert_eq!(ok.scene.window.title, "Hallo");
    let bad = run("fenster.name := 'Hallo'", Dialect::Eos1, 10);
    assert!(matches!(bad.status, StepStatus::Error(_)));
}

#[test]
fn robot_class_has_a_clear_message() {
    let st = run("k:Roboter", Dialect::Eos2, 10);
    assert!(matches!(st.status, StepStatus::Error(ref m) if m.contains("Roboter")));
}

#[test]
fn colors_hex_and_names() {
    let st = finished("r:Rechteck\nr.füllfarbe := #ff0000\nk:Kreis\nk.füllfarbe := hellgrün", Dialect::Eos2);
    assert_eq!(prop(obj(&st, "r"), "füllfarbe"), "#ff0000");
    assert_eq!(prop(obj(&st, "k"), "füllfarbe"), "#90ee90");
}

#[test]
fn rotation_loop_with_group() {
    let st = finished(
        "t:Turtle\ng:Gruppe\nwiederhole 5 mal\n g.kopiere(t)\n g.drehen(60)\n*wiederhole\ng.schlucke(t)",
        Dialect::Eos3,
    );
    assert_eq!(st.scene.nodes.len(), 1);
}

#[test]
fn legacy_example_shapes_parse() {
    // Aufbau wie ein klassisches Beispiel: mehrere Anweisungen pro Zeile, ASCII-Umlaute
    finished(
        "k:KREIS f:FENSTER i:Integer Radius:integer\nf.zeichne(k)\ni := 0 Radius := 30\nwiederhole 361 mal\n k.MittexSetzen( round(Radius * sin(i)) )\n k.MitteySetzen( round(Radius * cos(i)) )\n i := i + 1\n wenn i = 361 dann i := 0 *wenn\n*wiederhole",
        Dialect::Eos1,
    );
}
