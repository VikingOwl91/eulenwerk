//! Serialisierbare 2D-Szene und Inspektor-Daten.

use crate::json::{arr, num, ObjWriter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillStyle {
    Solid,
    Transparent,
    Hatched,
    Checkered,
}

impl FillStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            FillStyle::Solid => "solid",
            FillStyle::Transparent => "transparent",
            FillStyle::Hatched => "hatched",
            FillStyle::Checkered => "checkered",
        }
    }

    /// Deutscher Name wie in EOS.
    pub fn german(&self) -> &'static str {
        match self {
            FillStyle::Solid => "ausgemalt",
            FillStyle::Transparent => "durchsichtig",
            FillStyle::Hatched => "schraffiert",
            FillStyle::Checkered => "kariert",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineStyle {
    Solid,
    Dashed,
    Dotted,
    Invisible,
}

impl LineStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            LineStyle::Solid => "solid",
            LineStyle::Dashed => "dashed",
            LineStyle::Dotted => "dotted",
            LineStyle::Invisible => "invisible",
        }
    }

    pub fn german(&self) -> &'static str {
        match self {
            LineStyle::Solid => "durchgezogen",
            LineStyle::Dashed => "gestrichelt",
            LineStyle::Dotted => "gepunktet",
            LineStyle::Invisible => "unsichtbar",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TurtleSegment {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub color: String,
    pub width: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShapeKind {
    Rect { l: f64, b: f64, r: f64, t: f64 },
    Ellipse { cx: f64, cy: f64, rx: f64, ry: f64 },
    Triangle { p: [(f64, f64); 3] },
    Line { x1: f64, y1: f64, x2: f64, y2: f64 },
    TextBox {
        l: f64,
        b: f64,
        r: f64,
        t: f64,
        lines: Vec<String>,
        font_size: f64,
        color: String,
        h_align: String,
        v_align: String,
        transparent_bg: bool,
    },
    Turtle {
        x: f64,
        y: f64,
        heading: f64,
        pen_down: bool,
        turtle_visible: bool,
        strokes: Vec<TurtleSegment>,
        polygons: Vec<Vec<(f64, f64)>>,
    },
    Group { children: Vec<SceneNode> },
    Image { l: f64, b: f64, r: f64, t: f64, path: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneNode {
    pub id: usize,
    pub name: String,
    pub class_name: String,
    pub visible: bool,
    /// Affine Matrix `[a, b, c, d, e, f]` wie bei Canvas `transform`.
    pub m: [f64; 6],
    pub fill_color: String,
    pub fill_style: FillStyle,
    pub stroke_color: String,
    pub stroke_width: f64,
    pub stroke_style: LineStyle,
    pub kind: ShapeKind,
}

fn pts_json(p: &[(f64, f64)]) -> String {
    arr(p.iter().map(|(x, y)| format!("[{},{}]", num(*x), num(*y))))
}

impl SceneNode {
    pub fn to_json(&self) -> String {
        let mut o = ObjWriter::new();
        o.int("id", self.id as i64)
            .str("name", &self.name)
            .str("class", &self.class_name)
            .bool("visible", self.visible)
            .raw("m", &arr(self.m.iter().map(|v| num(*v))))
            .str("fill", &self.fill_color)
            .str("fillStyle", self.fill_style.as_str())
            .str("stroke", &self.stroke_color)
            .num("strokeWidth", self.stroke_width)
            .str("strokeStyle", self.stroke_style.as_str());
        match &self.kind {
            ShapeKind::Rect { l, b, r, t } => {
                o.str("kind", "rect").num("l", *l).num("b", *b).num("r", *r).num("t", *t);
            }
            ShapeKind::Ellipse { cx, cy, rx, ry } => {
                o.str("kind", "ellipse").num("cx", *cx).num("cy", *cy).num("rx", *rx).num("ry", *ry);
            }
            ShapeKind::Triangle { p } => {
                o.str("kind", "triangle").raw("points", &pts_json(p));
            }
            ShapeKind::Line { x1, y1, x2, y2 } => {
                o.str("kind", "line").num("x1", *x1).num("y1", *y1).num("x2", *x2).num("y2", *y2);
            }
            ShapeKind::TextBox { l, b, r, t, lines, font_size, color, h_align, v_align, transparent_bg } => {
                o.str("kind", "text")
                    .num("l", *l)
                    .num("b", *b)
                    .num("r", *r)
                    .num("t", *t)
                    .raw("lines", &arr(lines.iter().map(|s| crate::json::esc(s))))
                    .num("fontSize", *font_size)
                    .str("color", color)
                    .str("hAlign", h_align)
                    .str("vAlign", v_align)
                    .bool("transparentBg", *transparent_bg);
            }
            ShapeKind::Turtle { x, y, heading, pen_down, turtle_visible, strokes, polygons } => {
                let segs = arr(strokes.iter().map(|s| {
                    format!(
                        "[{},{},{},{},{},{}]",
                        num(s.x1),
                        num(s.y1),
                        num(s.x2),
                        num(s.y2),
                        crate::json::esc(&s.color),
                        num(s.width)
                    )
                }));
                let polys = arr(polygons.iter().map(|p| pts_json(p)));
                o.str("kind", "turtle")
                    .num("x", *x)
                    .num("y", *y)
                    .num("heading", *heading)
                    .bool("penDown", *pen_down)
                    .bool("turtleVisible", *turtle_visible)
                    .raw("strokes", &segs)
                    .raw("polygons", &polys);
            }
            ShapeKind::Group { children } => {
                o.str("kind", "group").raw("children", &arr(children.iter().map(|c| c.to_json())));
            }
            ShapeKind::Image { l, b, r, t, path } => {
                o.str("kind", "image").num("l", *l).num("b", *b).num("r", *r).num("t", *t).str("path", path);
            }
        }
        o.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WindowConfig {
    pub title: String,
    pub bg_color: String,
    pub grid_visible: bool,
    pub grid_color: String,
}

impl Default for WindowConfig {
    fn default() -> Self {
        WindowConfig {
            title: "EOS".to_string(),
            bg_color: "#ffffff".to_string(),
            grid_visible: true,
            grid_color: "#d0d7de".to_string(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene2D {
    pub window: WindowConfig,
    pub nodes: Vec<SceneNode>,
}

impl Scene2D {
    pub fn to_json(&self) -> String {
        let mut w = ObjWriter::new();
        w.str("title", &self.window.title)
            .str("bg", &self.window.bg_color)
            .bool("grid", self.window.grid_visible)
            .str("gridColor", &self.window.grid_color);
        let mut o = ObjWriter::new();
        o.raw("window", &w.finish()).raw("nodes", &arr(self.nodes.iter().map(|n| n.to_json())));
        o.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ObjectSnapshot {
    pub name: String,
    pub class_name: String,
    pub properties: Vec<(String, String)>,
}

impl ObjectSnapshot {
    pub fn to_json(&self) -> String {
        let props = arr(self.properties.iter().map(|(k, v)| {
            format!("[{},{}]", crate::json::esc(k), crate::json::esc(v))
        }));
        let mut o = ObjWriter::new();
        o.str("name", &self.name).str("class", &self.class_name).raw("properties", &props);
        o.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub line: usize,
    pub col: usize,
    pub severity: String,
    pub message: String,
}

impl Diagnostic {
    pub fn error(line: usize, col: usize, message: impl Into<String>) -> Self {
        Diagnostic { line, col, severity: "error".into(), message: message.into() }
    }

    pub fn warning(line: usize, col: usize, message: impl Into<String>) -> Self {
        Diagnostic { line, col, severity: "warning".into(), message: message.into() }
    }

    pub fn is_error(&self) -> bool {
        self.severity == "error"
    }

    pub fn to_json(&self) -> String {
        let mut o = ObjWriter::new();
        o.int("line", self.line as i64)
            .int("col", self.col as i64)
            .str("severity", &self.severity)
            .str("message", &self.message);
        o.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_json_has_nodes() {
        let mut s = Scene2D::default();
        s.nodes.push(SceneNode {
            id: 1,
            name: "r".into(),
            class_name: "Rechteck".into(),
            visible: true,
            m: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            fill_color: "#ff0000".into(),
            fill_style: FillStyle::Solid,
            stroke_color: "#000000".into(),
            stroke_width: 1.0,
            stroke_style: LineStyle::Solid,
            kind: ShapeKind::Rect { l: -1.0, b: -1.0, r: 1.0, t: 1.0 },
        });
        let j = s.to_json();
        assert!(j.contains("\"kind\":\"rect\""));
        assert!(j.contains("\"nodes\":[{"));
    }

    #[test]
    fn diagnostic_json() {
        let d = Diagnostic::error(3, 4, "kaputt \"x\"");
        assert!(d.to_json().contains("\\\"x\\\""));
        assert!(d.is_error());
    }
}
