//! Die 2D-Welt: Objekte, Transformationen und Szenenaufbau.

use wb_core::{FillStyle, LineStyle, Scene2D, SceneNode, ShapeKind, TurtleSegment, WindowConfig};

use crate::lexer::norm;
use crate::value::{fmt_real, parse_color, Value};
use crate::Dialect;

pub type M = [f64; 6];
pub const IDENTITY: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// Wendet zuerst `b`, dann `a` an.
pub fn mul(a: &M, b: &M) -> M {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

pub fn apply(m: &M, p: (f64, f64)) -> (f64, f64) {
    (m[0] * p.0 + m[2] * p.1 + m[4], m[1] * p.0 + m[3] * p.1 + m[5])
}

fn translate(dx: f64, dy: f64) -> M {
    [1.0, 0.0, 0.0, 1.0, dx, dy]
}

/// Lineare Abbildung `lin` um den Punkt `p`.
fn about(p: (f64, f64), lin: M) -> M {
    mul(&translate(p.0, p.1), &mul(&lin, &translate(-p.0, -p.1)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Fenster,
    Rechteck,
    Quadrat,
    Kreis,
    Ellipse,
    Dreieck,
    Linie,
    Textfeld,
    Turtle,
    Gruppe,
    Grafik,
}

impl Class {
    pub fn name(&self) -> &'static str {
        match self {
            Class::Fenster => "Fenster",
            Class::Rechteck => "Rechteck",
            Class::Quadrat => "Quadrat",
            Class::Kreis => "Kreis",
            Class::Ellipse => "Ellipse",
            Class::Dreieck => "Dreieck",
            Class::Linie => "Linie",
            Class::Textfeld => "Textfeld",
            Class::Turtle => "Turtle",
            Class::Gruppe => "Gruppe",
            Class::Grafik => "Grafik",
        }
    }

    pub fn from_norm(n: &str) -> Option<Class> {
        Some(match n {
            "fenster" => Class::Fenster,
            "rechteck" => Class::Rechteck,
            "quadrat" => Class::Quadrat,
            "kreis" => Class::Kreis,
            "ellipse" => Class::Ellipse,
            "dreieck" => Class::Dreieck,
            "linie" => Class::Linie,
            "textfeld" => Class::Textfeld,
            "turtle" => Class::Turtle,
            "gruppe" => Class::Gruppe,
            "grafik" => Class::Grafik,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct TurtleState {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub pen_down: bool,
    pub shown: bool,
    pub color: String,
    pub width: f64,
    pub segs: Vec<TurtleSegment>,
    pub polys: Vec<Vec<(f64, f64)>>,
    pub cur: Option<Vec<(f64, f64)>>,
}

impl TurtleState {
    fn new() -> Self {
        TurtleState {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
            pen_down: true,
            shown: true,
            color: "#000000".into(),
            width: 1.0,
            segs: Vec::new(),
            polys: Vec::new(),
            cur: None,
        }
    }

    fn close_poly(&mut self) {
        if let Some(c) = self.cur.take() {
            if c.len() >= 3 {
                self.polys.push(c);
            }
        }
    }

    fn forward(&mut self, d: f64) {
        let rad = self.heading.to_radians();
        let (nx, ny) = (self.x + d * rad.cos(), self.y + d * rad.sin());
        if self.pen_down {
            self.segs.push(TurtleSegment {
                x1: self.x,
                y1: self.y,
                x2: nx,
                y2: ny,
                color: self.color.clone(),
                width: self.width,
            });
        }
        if let Some(c) = &mut self.cur {
            c.push((nx, ny));
        }
        self.x = nx;
        self.y = ny;
    }
}

#[derive(Clone, Debug)]
pub enum Geom {
    None,
    Rect { l: f64, b: f64, r: f64, t: f64 },
    Ellipse { cx: f64, cy: f64, rx: f64, ry: f64 },
    Triangle([(f64, f64); 3]),
    Line { x1: f64, y1: f64, x2: f64, y2: f64 },
    Text {
        l: f64,
        b: f64,
        r: f64,
        t: f64,
        lines: Vec<String>,
        font: f64,
        color: String,
        h: String,
        v: String,
        transparent: bool,
        auto: bool,
    },
    Turtle(Box<TurtleState>),
    Group(Vec<usize>),
    Image { l: f64, b: f64, r: f64, t: f64, path: String },
}

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub class: Class,
    pub visible: bool,
    /// Wird nur über eine Gruppe gezeichnet.
    pub absorbed: bool,
    pub m: M,
    pub fill_color: String,
    pub fill_style: FillStyle,
    pub stroke_color: String,
    pub stroke_width: f64,
    pub stroke_style: LineStyle,
    pub geom: Geom,
}

pub struct World2D {
    pub dialect: Dialect,
    pub nodes: Vec<Node>,
    pub order: Vec<usize>,
    pub title: String,
    pub bg: String,
    pub grid: bool,
    pub grid_color: String,
}

fn num_arg(args: &[Value], i: usize) -> Result<f64, String> {
    match args.get(i) {
        Some(v) => v.as_f64(),
        None => Err("Zu wenige Argumente".to_string()),
    }
}

fn need(args: &[Value], n: usize) -> Result<(), String> {
    if args.len() < n {
        Err(format!("Erwartet {} Argument(e), bekommen {}", n, args.len()))
    } else {
        Ok(())
    }
}

fn color_arg(v: &Value) -> Result<String, String> {
    match v {
        Value::Color(c) => Ok(c.clone()),
        Value::Str(s) => parse_color(s).ok_or_else(|| format!("Unbekannte Farbe '{}'", s)),
        other => Err(format!("Farbe erwartet, aber {} bekommen", other.type_name())),
    }
}

fn enum_arg(v: &Value) -> Result<String, String> {
    match v {
        Value::Enum(e) => Ok(e.clone()),
        Value::Str(s) => Ok(norm(s)),
        other => Err(format!("Konstante erwartet, aber {} bekommen", other.type_name())),
    }
}

fn fill_from(s: &str) -> Result<FillStyle, String> {
    match s {
        "ausgemalt" => Ok(FillStyle::Solid),
        "durchsichtig" => Ok(FillStyle::Transparent),
        "schraffiert" => Ok(FillStyle::Hatched),
        "kariert" => Ok(FillStyle::Checkered),
        other => Err(format!("Unbekannte Füllart '{}'", other)),
    }
}

fn line_from(s: &str) -> Result<LineStyle, String> {
    match s {
        "durchgezogen" => Ok(LineStyle::Solid),
        "gestrichelt" => Ok(LineStyle::Dashed),
        "gepunktet" => Ok(LineStyle::Dotted),
        "unsichtbar" => Ok(LineStyle::Invisible),
        other => Err(format!("Unbekannte Linienart '{}'", other)),
    }
}

fn bbox(pts: &[(f64, f64)]) -> Option<(f64, f64, f64, f64)> {
    let first = pts.first()?;
    let mut b = (first.0, first.1, first.0, first.1);
    for p in pts {
        b.0 = b.0.min(p.0);
        b.1 = b.1.min(p.1);
        b.2 = b.2.max(p.0);
        b.3 = b.3.max(p.1);
    }
    Some(b)
}

fn mean(pts: &[(f64, f64)]) -> (f64, f64) {
    if pts.is_empty() {
        return (0.0, 0.0);
    }
    let n = pts.len() as f64;
    (pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n)
}

impl World2D {
    pub fn new(dialect: Dialect) -> Self {
        let window = Node {
            name: "fenster".into(),
            class: Class::Fenster,
            visible: true,
            absorbed: false,
            m: IDENTITY,
            fill_color: "#ffffff".into(),
            fill_style: FillStyle::Transparent,
            stroke_color: "#000000".into(),
            stroke_width: 1.0,
            stroke_style: LineStyle::Solid,
            geom: Geom::None,
        };
        World2D {
            dialect,
            nodes: vec![window],
            order: Vec::new(),
            title: "EOS".into(),
            bg: "#ffffff".into(),
            grid: true,
            grid_color: "#d0d7de".into(),
        }
    }

    pub fn create(&mut self, class: Class, name: &str) -> usize {
        if class == Class::Fenster {
            return 0;
        }
        let geom = match class {
            Class::Rechteck | Class::Quadrat => Geom::Rect { l: -10.0, b: -10.0, r: 10.0, t: 10.0 },
            Class::Kreis => Geom::Ellipse { cx: 0.0, cy: 0.0, rx: 10.0, ry: 10.0 },
            Class::Ellipse => Geom::Ellipse { cx: 0.0, cy: 0.0, rx: 20.0, ry: 10.0 },
            Class::Dreieck => Geom::Triangle([(-10.0, -10.0), (10.0, -10.0), (0.0, 10.0)]),
            Class::Linie => Geom::Line { x1: -10.0, y1: 0.0, x2: 10.0, y2: 0.0 },
            Class::Textfeld => Geom::Text {
                l: -20.0,
                b: -5.0,
                r: 20.0,
                t: 5.0,
                lines: Vec::new(),
                font: 10.0,
                color: "#000000".into(),
                h: "zentriert".into(),
                v: "mittig".into(),
                transparent: false,
                auto: true,
            },
            Class::Turtle => Geom::Turtle(Box::new(TurtleState::new())),
            Class::Gruppe => Geom::Group(Vec::new()),
            Class::Grafik => Geom::Image { l: -20.0, b: -20.0, r: 20.0, t: 20.0, path: String::new() },
            Class::Fenster => Geom::None,
        };
        let fill_style = match class {
            Class::Turtle | Class::Linie | Class::Gruppe => FillStyle::Transparent,
            _ => FillStyle::Solid,
        };
        let node = Node {
            name: name.to_string(),
            class,
            visible: true,
            absorbed: false,
            m: IDENTITY,
            fill_color: "#ffffff".into(),
            fill_style,
            stroke_color: "#000000".into(),
            stroke_width: 1.0,
            stroke_style: LineStyle::Solid,
            geom,
        };
        self.nodes.push(node);
        let id = self.nodes.len() - 1;
        self.order.push(id);
        id
    }

    pub fn class_of(&self, id: usize) -> Class {
        self.nodes[id].class
    }

    pub fn set_name(&mut self, id: usize, name: &str) {
        if id != 0 {
            self.nodes[id].name = name.to_string();
        }
    }

    // ---------- Geometrie ----------

    fn text_box(&self, id: usize) -> (f64, f64, f64, f64) {
        if let Geom::Text { l, b, r, t, lines, font, auto, .. } = &self.nodes[id].geom {
            if *auto {
                let chars = lines.iter().map(|s| s.chars().count()).max().unwrap_or(1).max(1) as f64;
                let w = chars * font * 0.6 + 4.0;
                let h = lines.len().max(1) as f64 * font * 1.3 + 2.0;
                let (cx, cy) = ((l + r) / 2.0, (b + t) / 2.0);
                return (cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0);
            }
            return (*l, *b, *r, *t);
        }
        (0.0, 0.0, 0.0, 0.0)
    }

    /// Punkte in den lokalen Koordinaten des Knotens (ohne seine eigene Matrix).
    fn local_pts(&self, id: usize) -> Vec<(f64, f64)> {
        let corners = |l: f64, b: f64, r: f64, t: f64| vec![(l, b), (r, b), (r, t), (l, t)];
        match &self.nodes[id].geom {
            Geom::None => vec![],
            Geom::Rect { l, b, r, t } | Geom::Image { l, b, r, t, .. } => corners(*l, *b, *r, *t),
            Geom::Ellipse { cx, cy, rx, ry } => corners(cx - rx, cy - ry, cx + rx, cy + ry),
            Geom::Triangle(p) => p.to_vec(),
            Geom::Line { x1, y1, x2, y2 } => vec![(*x1, *y1), (*x2, *y2)],
            Geom::Text { .. } => {
                let (l, b, r, t) = self.text_box(id);
                corners(l, b, r, t)
            }
            Geom::Turtle(ts) => {
                let mut v: Vec<(f64, f64)> = Vec::new();
                for s in &ts.segs {
                    v.push((s.x1, s.y1));
                    v.push((s.x2, s.y2));
                }
                for p in &ts.polys {
                    v.extend(p.iter().cloned());
                }
                if let Some(c) = &ts.cur {
                    v.extend(c.iter().cloned());
                }
                if v.is_empty() {
                    v.push((ts.x, ts.y));
                }
                v
            }
            Geom::Group(children) => {
                let mut v = Vec::new();
                for &c in children {
                    let m = self.nodes[c].m;
                    v.extend(self.local_pts(c).into_iter().map(|p| apply(&m, p)));
                }
                v
            }
        }
    }

    pub fn world_bbox(&self, id: usize) -> Option<(f64, f64, f64, f64)> {
        let m = self.nodes[id].m;
        let pts: Vec<_> = self.local_pts(id).into_iter().map(|p| apply(&m, p)).collect();
        bbox(&pts)
    }

    fn local_bbox_center(&self, id: usize) -> (f64, f64) {
        match bbox(&self.local_pts(id)) {
            Some((a, b, c, d)) => ((a + c) / 2.0, (b + d) / 2.0),
            None => (0.0, 0.0),
        }
    }

    fn local_centroid(&self, id: usize) -> (f64, f64) {
        match &self.nodes[id].geom {
            Geom::Triangle(p) => mean(p),
            Geom::Line { x1, y1, x2, y2 } => ((x1 + x2) / 2.0, (y1 + y2) / 2.0),
            Geom::Turtle(_) => mean(&self.local_pts(id)),
            Geom::Group(children) => {
                let pts: Vec<_> = children
                    .iter()
                    .map(|&c| apply(&self.nodes[c].m, self.local_centroid(c)))
                    .collect();
                mean(&pts)
            }
            _ => self.local_bbox_center(id),
        }
    }

    fn pivot_world(&self, id: usize) -> (f64, f64) {
        let local = if self.dialect == Dialect::Eos1 {
            self.local_bbox_center(id)
        } else {
            self.local_centroid(id)
        };
        apply(&self.nodes[id].m, local)
    }

    fn transform(&mut self, id: usize, t: &M) {
        let m = self.nodes[id].m;
        self.nodes[id].m = mul(t, &m);
    }

    fn move_by(&mut self, id: usize, dx: f64, dy: f64) {
        self.transform(id, &translate(dx, dy));
    }

    fn rotate(&mut self, id: usize, deg: f64) {
        let p = self.pivot_world(id);
        let (s, c) = deg.to_radians().sin_cos();
        self.transform(id, &about(p, [c, s, -s, c, 0.0, 0.0]));
    }

    fn scale(&mut self, id: usize, fx: f64, fy: f64) {
        let p = self.pivot_world(id);
        self.transform(id, &about(p, [fx, 0.0, 0.0, fy, 0.0, 0.0]));
    }

    fn center(&self, id: usize) -> (f64, f64) {
        match self.world_bbox(id) {
            Some((a, b, c, d)) => ((a + c) / 2.0, (b + d) / 2.0),
            None => (0.0, 0.0),
        }
    }

    // ---------- Eigenschaften ----------

    pub fn get_prop(&self, id: usize, p: &str) -> Result<Value, String> {
        let n = &self.nodes[id];
        let bb = self.world_bbox(id).unwrap_or((0.0, 0.0, 0.0, 0.0));
        let v = match p {
            "name" => Value::Str(if id == 0 { self.title.clone() } else { n.name.clone() }),
            "sichtbar" => Value::Bool(n.visible),
            "fuellfarbe" => Value::Color(n.fill_color.clone()),
            "fuellart" => Value::Enum(n.fill_style.german().to_string()),
            "randfarbe" => Value::Color(n.stroke_color.clone()),
            "randstaerke" | "linienstaerke" => Value::Real(n.stroke_width),
            "randart" | "linienart" => Value::Enum(n.stroke_style.german().to_string()),
            "farbe" => Value::Color(n.stroke_color.clone()),
            "links" if id != 0 => Value::Real(bb.0),
            "rechts" if id != 0 => Value::Real(bb.2),
            "oben" if id != 0 => Value::Real(bb.3),
            "unten" if id != 0 => Value::Real(bb.1),
            "breite" if id != 0 => Value::Real(bb.2 - bb.0),
            "hoehe" if id != 0 => Value::Real(bb.3 - bb.1),
            "mittex" if id != 0 => Value::Real((bb.0 + bb.2) / 2.0),
            "mittey" if id != 0 => Value::Real((bb.1 + bb.3) / 2.0),
            "radius" | "radiusx" if matches!(n.geom, Geom::Ellipse { .. }) => match &n.geom {
                Geom::Ellipse { rx, .. } => Value::Real(*rx),
                _ => unreachable!(),
            },
            "radiusy" if matches!(n.geom, Geom::Ellipse { .. }) => match &n.geom {
                Geom::Ellipse { ry, .. } => Value::Real(*ry),
                _ => unreachable!(),
            },
            "x" | "y" | "winkel" if matches!(n.geom, Geom::Turtle(_)) => match &n.geom {
                Geom::Turtle(ts) => Value::Real(match p {
                    "x" => ts.x,
                    "y" => ts.y,
                    _ => ts.heading,
                }),
                _ => unreachable!(),
            },
            "text" if matches!(n.geom, Geom::Text { .. }) => match &n.geom {
                Geom::Text { lines, .. } => Value::Str(lines.join("\n")),
                _ => unreachable!(),
            },
            "hintergrundfarbe" if id == 0 => Value::Color(self.bg.clone()),
            "gitterfarbe" if id == 0 => Value::Color(self.grid_color.clone()),
            "gitter" if id == 0 => Value::Bool(self.grid),
            _ => {
                return Err(format!("Eigenschaft '{}' gibt es bei {} nicht", p, n.class.name()));
            }
        };
        Ok(v)
    }

    pub fn set_prop(&mut self, id: usize, p: &str, args: &[Value]) -> Result<(), String> {
        need(args, 1)?;
        let class = self.nodes[id].class;
        if id == 0 {
            return match p {
                "name" => {
                    self.title = args[0].display();
                    Ok(())
                }
                "hintergrundfarbe" => {
                    self.bg = color_arg(&args[0])?;
                    Ok(())
                }
                "gitterfarbe" => {
                    self.grid_color = color_arg(&args[0])?;
                    Ok(())
                }
                "gitter" => {
                    self.grid = args[0].as_bool()?;
                    Ok(())
                }
                _ => Err(format!("Eigenschaft '{}' gibt es bei Fenster nicht", p)),
            };
        }
        match p {
            "name" => self.nodes[id].name = args[0].display(),
            "sichtbar" => self.nodes[id].visible = args[0].as_bool()?,
            "fuellfarbe" => self.nodes[id].fill_color = color_arg(&args[0])?,
            "fuellart" => {
                let fs = fill_from(&enum_arg(&args[0])?)?;
                self.nodes[id].fill_style = fs;
                if let Geom::Turtle(ts) = &mut self.nodes[id].geom {
                    if fs == FillStyle::Transparent {
                        ts.close_poly();
                    } else if ts.cur.is_none() {
                        ts.cur = Some(vec![(ts.x, ts.y)]);
                    }
                }
            }
            "randfarbe" => self.nodes[id].stroke_color = color_arg(&args[0])?,
            "randstaerke" => self.nodes[id].stroke_width = args[0].as_f64()?.max(0.0),
            "randart" | "linienart" => self.nodes[id].stroke_style = line_from(&enum_arg(&args[0])?)?,
            "farbe" => {
                if class == Class::Textfeld {
                    return self.set_prop(id, "schriftfarbe", args);
                }
                let c = color_arg(&args[0])?;
                if let Geom::Turtle(ts) = &mut self.nodes[id].geom {
                    ts.color = c.clone();
                }
                self.nodes[id].stroke_color = c;
            }
            "linienstaerke" => {
                let w = args[0].as_f64()?.max(0.0);
                if let Geom::Turtle(ts) = &mut self.nodes[id].geom {
                    ts.width = w;
                }
                self.nodes[id].stroke_width = w;
            }
            "links" | "rechts" | "oben" | "unten" => self.set_edge(id, p, args[0].as_f64()?)?,
            "breite" | "hoehe" => self.set_size(id, p, args[0].as_f64()?)?,
            "mittex" => {
                let (cx, _) = self.center(id);
                let dx = args[0].as_f64()? - cx;
                self.move_by(id, dx, 0.0);
            }
            "mittey" => {
                let (_, cy) = self.center(id);
                let dy = args[0].as_f64()? - cy;
                self.move_by(id, 0.0, dy);
            }
            "mittelpunkt" => {
                need(args, 2)?;
                let (cx, cy) = self.center(id);
                let (dx, dy) = (args[0].as_f64()? - cx, args[1].as_f64()? - cy);
                self.move_by(id, dx, dy);
            }
            "radius" => {
                let r = args[0].as_f64()?.abs();
                match &mut self.nodes[id].geom {
                    Geom::Ellipse { rx, ry, .. } => {
                        *rx = r;
                        *ry = r;
                    }
                    _ => return Err(format!("'radius' gibt es bei {} nicht", class.name())),
                }
            }
            "radiusx" | "radiusy" => {
                let r = args[0].as_f64()?.abs();
                match &mut self.nodes[id].geom {
                    Geom::Ellipse { rx, ry, .. } => {
                        if p == "radiusx" {
                            *rx = r
                        } else {
                            *ry = r
                        }
                    }
                    _ => return Err(format!("'{}' gibt es bei {} nicht", p, class.name())),
                }
            }
            "ecken" => self.set_corners(id, args)?,
            "linksoben" | "rechtsunten" => {
                need(args, 2)?;
                let bb = self.world_bbox(id).ok_or("Objekt ist leer")?;
                let (x, y) = (args[0].as_f64()?, args[1].as_f64()?);
                if p == "linksoben" {
                    self.move_by(id, x - bb.0, y - bb.3);
                } else {
                    self.move_by(id, x - bb.2, y - bb.1);
                }
            }
            "endpunkte" => {
                need(args, 4)?;
                let v = [num_arg(args, 0)?, num_arg(args, 1)?, num_arg(args, 2)?, num_arg(args, 3)?];
                match &mut self.nodes[id].geom {
                    Geom::Line { x1, y1, x2, y2 } => {
                        *x1 = v[0];
                        *y1 = v[1];
                        *x2 = v[2];
                        *y2 = v[3];
                    }
                    _ => return Err(format!("'endpunkte' gibt es bei {} nicht", class.name())),
                }
                self.nodes[id].m = IDENTITY;
            }
            "zentrum" => {
                need(args, 2)?;
                let (x, y) = (args[0].as_f64()?, args[1].as_f64()?);
                match &mut self.nodes[id].geom {
                    Geom::Turtle(ts) => {
                        ts.x = x;
                        ts.y = y;
                        if let Some(c) = &mut ts.cur {
                            c.push((x, y));
                        }
                    }
                    _ => return Err(format!("'zentrum' gibt es bei {} nicht", class.name())),
                }
            }
            "turtlesichtbar" => match &mut self.nodes[id].geom {
                Geom::Turtle(ts) => ts.shown = args[0].as_bool()?,
                _ => return Err(format!("'turtlesichtbar' gibt es bei {} nicht", class.name())),
            },
            "text" | "schriftgroesse" | "schriftfarbe" | "ausrichtunghorizontal" | "ausrichtungvertikal"
            | "groesseautomatischanpassen" | "durchsichtig" => self.set_text_prop(id, p, args)?,
            _ => return Err(format!("Eigenschaft '{}' gibt es bei {} nicht", p, class.name())),
        }
        Ok(())
    }

    fn set_text_prop(&mut self, id: usize, p: &str, args: &[Value]) -> Result<(), String> {
        let class = self.nodes[id].class;
        match &mut self.nodes[id].geom {
            Geom::Text { lines, font, color, h, v, transparent, auto, .. } => match p {
                "text" => *lines = args[0].display().split('\n').map(|s| s.to_string()).collect(),
                "schriftgroesse" => *font = args[0].as_f64()?.max(1.0),
                "schriftfarbe" => *color = color_arg(&args[0])?,
                "ausrichtunghorizontal" => *h = enum_arg(&args[0])?,
                "ausrichtungvertikal" => *v = enum_arg(&args[0])?,
                "groesseautomatischanpassen" => *auto = args[0].as_bool()?,
                _ => *transparent = args[0].as_bool()?,
            },
            _ => return Err(format!("'{}' gibt es bei {} nicht", p, class.name())),
        }
        Ok(())
    }

    fn set_corners(&mut self, id: usize, args: &[Value]) -> Result<(), String> {
        let class = self.nodes[id].class;
        match &mut self.nodes[id].geom {
            Geom::Rect { l, b, r, t } => {
                need(args, 4)?;
                let (x1, y1, x2, y2) = (num_arg(args, 0)?, num_arg(args, 1)?, num_arg(args, 2)?, num_arg(args, 3)?);
                *l = x1.min(x2);
                *r = x1.max(x2);
                *b = y1.min(y2);
                *t = y1.max(y2);
            }
            Geom::Triangle(p) => {
                need(args, 6)?;
                for (i, pt) in p.iter_mut().enumerate() {
                    *pt = (num_arg(args, 2 * i)?, num_arg(args, 2 * i + 1)?);
                }
            }
            _ => return Err(format!("'ecken' gibt es bei {} nicht", class.name())),
        }
        self.nodes[id].m = IDENTITY;
        Ok(())
    }

    fn set_edge(&mut self, id: usize, edge: &str, v: f64) -> Result<(), String> {
        if let Geom::Rect { l, b, r, t } = &mut self.nodes[id].geom {
            match edge {
                "links" => *l = v,
                "rechts" => *r = v,
                "oben" => *t = v,
                _ => *b = v,
            }
            if *l > *r {
                std::mem::swap(l, r);
            }
            if *b > *t {
                std::mem::swap(b, t);
            }
            return Ok(());
        }
        let bb = self.world_bbox(id).ok_or("Objekt ist leer")?;
        match edge {
            "links" => self.move_by(id, v - bb.0, 0.0),
            "rechts" => self.move_by(id, v - bb.2, 0.0),
            "oben" => self.move_by(id, 0.0, v - bb.3),
            _ => self.move_by(id, 0.0, v - bb.1),
        }
        Ok(())
    }

    fn set_size(&mut self, id: usize, which: &str, v: f64) -> Result<(), String> {
        let class = self.nodes[id].class;
        let v = v.abs();
        match &mut self.nodes[id].geom {
            Geom::Rect { l, b, r, t } | Geom::Image { l, b, r, t, .. } => {
                if which == "breite" {
                    let c = (*l + *r) / 2.0;
                    *l = c - v / 2.0;
                    *r = c + v / 2.0;
                } else {
                    let c = (*b + *t) / 2.0;
                    *b = c - v / 2.0;
                    *t = c + v / 2.0;
                }
                Ok(())
            }
            Geom::Text { l, b, r, t, auto, .. } => {
                *auto = false;
                if which == "breite" {
                    let c = (*l + *r) / 2.0;
                    *l = c - v / 2.0;
                    *r = c + v / 2.0;
                } else {
                    let c = (*b + *t) / 2.0;
                    *b = c - v / 2.0;
                    *t = c + v / 2.0;
                }
                Ok(())
            }
            _ => Err(format!("'{}' gibt es bei {} nicht", which, class.name())),
        }
    }

    // ---------- Methoden ----------

    pub fn call_method(&mut self, id: usize, name: &str, args: &[Value]) -> Result<Value, String> {
        let class = self.nodes[id].class;
        if id == 0 {
            match name {
                "zeichne" => {
                    need(args, 1)?;
                    match args[0] {
                        Value::Obj(o) if o != 0 => {
                            self.nodes[o].visible = true;
                            self.nodes[o].absorbed = false;
                            self.order.retain(|x| *x != o);
                            self.order.push(o);
                            return Ok(Value::Void);
                        }
                        _ => return Err("zeichne erwartet ein Objekt".into()),
                    }
                }
                "gitterein" => {
                    self.grid = true;
                    return Ok(Value::Void);
                }
                "gitteraus" => {
                    self.grid = false;
                    return Ok(Value::Void);
                }
                "leeren" | "loeschen" => {
                    for n in self.nodes.iter_mut().skip(1) {
                        n.visible = false;
                    }
                    return Ok(Value::Void);
                }
                _ => {}
            }
        } else {
            match name {
                "verschieben" => {
                    need(args, 2)?;
                    self.move_by(id, num_arg(args, 0)?, num_arg(args, 1)?);
                    return Ok(Value::Void);
                }
                "verschiebennach" => {
                    need(args, 2)?;
                    return self.set_prop(id, "mittelpunkt", args).map(|_| Value::Void);
                }
                "drehen" => {
                    need(args, 1)?;
                    self.rotate(id, num_arg(args, 0)?);
                    return Ok(Value::Void);
                }
                "strecken" => {
                    need(args, 1)?;
                    let fx = num_arg(args, 0)?;
                    let fy = if args.len() > 1 { num_arg(args, 1)? } else { fx };
                    self.scale(id, fx, fy);
                    return Ok(Value::Void);
                }
                "spieglex" => {
                    self.scale(id, -1.0, 1.0);
                    return Ok(Value::Void);
                }
                "spiegley" => {
                    self.scale(id, 1.0, -1.0);
                    return Ok(Value::Void);
                }
                _ => {}
            }
            match class {
                Class::Gruppe => match name {
                    "kopiere" => {
                        need(args, 1)?;
                        let src = self.obj_arg(&args[0], id)?;
                        let copy = self.deep_clone(src);
                        self.nodes[copy].absorbed = true;
                        if let Geom::Group(ch) = &mut self.nodes[id].geom {
                            ch.push(copy);
                        }
                        return Ok(Value::Void);
                    }
                    "schlucke" => {
                        need(args, 1)?;
                        let src = self.obj_arg(&args[0], id)?;
                        self.nodes[src].absorbed = true;
                        if let Geom::Group(ch) = &mut self.nodes[id].geom {
                            if !ch.contains(&src) {
                                ch.push(src);
                            }
                        }
                        return Ok(Value::Void);
                    }
                    _ => {}
                },
                Class::Turtle => {
                    if let Some(v) = self.turtle_method(id, name, args)? {
                        return Ok(v);
                    }
                }
                Class::Textfeld => {
                    if name == "zeilehinzufuegen" {
                        need(args, 1)?;
                        if let Geom::Text { lines, .. } = &mut self.nodes[id].geom {
                            lines.push(args[0].display());
                        }
                        return Ok(Value::Void);
                    }
                }
                Class::Grafik => match name {
                    "ladebild" => {
                        need(args, 1)?;
                        if let Geom::Image { path, .. } = &mut self.nodes[id].geom {
                            *path = args[0].display();
                        }
                        return Ok(Value::Void);
                    }
                    "bildeinpassen" | "bildstrecken" | "bildabschneiden" => return Ok(Value::Void),
                    _ => {}
                },
                _ => {}
            }
        }
        if let Some(prop) = name.strip_suffix("setzen") {
            if !prop.is_empty() {
                self.set_prop(id, prop, args)?;
                return Ok(Value::Void);
            }
        }
        Err(format!("Methode '{}' gibt es bei {} nicht", name, class.name()))
    }

    fn turtle_method(&mut self, id: usize, name: &str, args: &[Value]) -> Result<Option<Value>, String> {
        let fill_active = self.nodes[id].fill_style != FillStyle::Transparent;
        let ts = match &mut self.nodes[id].geom {
            Geom::Turtle(ts) => ts,
            _ => return Ok(None),
        };
        match name {
            "vor" | "zurueck" => {
                need(args, 1)?;
                let d = num_arg(args, 0)?;
                ts.forward(if name == "vor" { d } else { -d });
            }
            "linksdrehen" | "links" => {
                need(args, 1)?;
                ts.heading += num_arg(args, 0)?;
            }
            "rechtsdrehen" | "rechts" => {
                need(args, 1)?;
                ts.heading -= num_arg(args, 0)?;
            }
            "stiftauf" => {
                ts.pen_down = false;
                ts.close_poly();
            }
            "stiftab" => {
                ts.pen_down = true;
                if fill_active && ts.cur.is_none() {
                    ts.cur = Some(vec![(ts.x, ts.y)]);
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(Value::Void))
    }

    fn obj_arg(&self, v: &Value, group: usize) -> Result<usize, String> {
        match v {
            Value::Obj(o) if *o != 0 && *o != group => Ok(*o),
            Value::Obj(_) => Err("Dieses Objekt kann nicht eingefügt werden".into()),
            other => Err(format!("Objekt erwartet, aber {} bekommen", other.type_name())),
        }
    }

    fn deep_clone(&mut self, id: usize) -> usize {
        let mut n = self.nodes[id].clone();
        if let Geom::Group(children) = &n.geom {
            let kids: Vec<usize> = children.clone();
            let copies: Vec<usize> = kids.into_iter().map(|c| self.deep_clone(c)).collect();
            for &c in &copies {
                self.nodes[c].absorbed = true;
            }
            n.geom = Geom::Group(copies);
        }
        self.nodes.push(n);
        self.nodes.len() - 1
    }

    // ---------- Ausgabe ----------

    fn scene_node(&self, id: usize) -> SceneNode {
        let n = &self.nodes[id];
        let kind = match &n.geom {
            Geom::None => ShapeKind::Group { children: vec![] },
            Geom::Rect { l, b, r, t } => ShapeKind::Rect { l: *l, b: *b, r: *r, t: *t },
            Geom::Ellipse { cx, cy, rx, ry } => ShapeKind::Ellipse { cx: *cx, cy: *cy, rx: *rx, ry: *ry },
            Geom::Triangle(p) => ShapeKind::Triangle { p: *p },
            Geom::Line { x1, y1, x2, y2 } => ShapeKind::Line { x1: *x1, y1: *y1, x2: *x2, y2: *y2 },
            Geom::Text { lines, font, color, h, v, transparent, .. } => {
                let (l, b, r, t) = self.text_box(id);
                ShapeKind::TextBox {
                    l,
                    b,
                    r,
                    t,
                    lines: lines.clone(),
                    font_size: *font,
                    color: color.clone(),
                    h_align: h.clone(),
                    v_align: v.clone(),
                    transparent_bg: *transparent,
                }
            }
            Geom::Turtle(ts) => {
                let mut polys = ts.polys.clone();
                if let Some(c) = &ts.cur {
                    if c.len() >= 3 {
                        polys.push(c.clone());
                    }
                }
                ShapeKind::Turtle {
                    x: ts.x,
                    y: ts.y,
                    heading: ts.heading,
                    pen_down: ts.pen_down,
                    turtle_visible: ts.shown,
                    strokes: ts.segs.clone(),
                    polygons: polys,
                }
            }
            Geom::Group(children) => ShapeKind::Group {
                children: children
                    .iter()
                    .filter(|&&c| self.nodes[c].visible)
                    .map(|&c| self.scene_node(c))
                    .collect(),
            },
            Geom::Image { l, b, r, t, path } => {
                ShapeKind::Image { l: *l, b: *b, r: *r, t: *t, path: path.clone() }
            }
        };
        SceneNode {
            id,
            name: n.name.clone(),
            class_name: n.class.name().to_string(),
            visible: n.visible,
            m: n.m,
            fill_color: n.fill_color.clone(),
            fill_style: n.fill_style,
            stroke_color: n.stroke_color.clone(),
            stroke_width: n.stroke_width,
            stroke_style: n.stroke_style,
            kind,
        }
    }

    pub fn scene(&self) -> Scene2D {
        Scene2D {
            window: WindowConfig {
                title: self.title.clone(),
                bg_color: self.bg.clone(),
                grid_visible: self.grid,
                grid_color: self.grid_color.clone(),
            },
            nodes: self
                .order
                .iter()
                .filter(|&&id| self.nodes[id].visible && !self.nodes[id].absorbed)
                .map(|&id| self.scene_node(id))
                .collect(),
        }
    }

    /// Eigenschaften für den Objektinspektor.
    pub fn describe(&self, id: usize) -> Vec<(String, String)> {
        let n = &self.nodes[id];
        let mut out: Vec<(String, String)> = Vec::new();
        let mut push = |k: &str, v: String| out.push((k.to_string(), v));
        if id == 0 {
            push("name", self.title.clone());
            push("hintergrundfarbe", self.bg.clone());
            push("gitter", if self.grid { "wahr".into() } else { "falsch".into() });
            return out;
        }
        push("sichtbar", if n.visible { "wahr".into() } else { "falsch".into() });
        if let Some(bb) = self.world_bbox(id) {
            push("links", fmt_real(bb.0));
            push("rechts", fmt_real(bb.2));
            push("oben", fmt_real(bb.3));
            push("unten", fmt_real(bb.1));
        }
        match &n.geom {
            Geom::Ellipse { rx, ry, .. } => {
                if (rx - ry).abs() < 1e-9 {
                    push("radius", fmt_real(*rx));
                } else {
                    push("radiusx", fmt_real(*rx));
                    push("radiusy", fmt_real(*ry));
                }
            }
            Geom::Turtle(ts) => {
                push("x", fmt_real(ts.x));
                push("y", fmt_real(ts.y));
                push("winkel", fmt_real(ts.heading));
                push("stift", if ts.pen_down { "unten".into() } else { "oben".into() });
            }
            Geom::Group(ch) => push("teile", ch.len().to_string()),
            Geom::Text { lines, .. } => push("zeilen", lines.len().to_string()),
            _ => {}
        }
        push("füllfarbe", n.fill_color.clone());
        push("füllart", n.fill_style.german().to_string());
        push("randfarbe", n.stroke_color.clone());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(d: Dialect) -> World2D {
        World2D::new(d)
    }

    #[test]
    fn matrix_rotation_about_pivot() {
        let m = about((10.0, 0.0), [0.0, 1.0, -1.0, 0.0, 0.0, 0.0]);
        let p = apply(&m, (11.0, 0.0));
        assert!((p.0 - 10.0).abs() < 1e-9 && (p.1 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn rect_corners_and_move() {
        let mut world = w(Dialect::Eos2);
        let r = world.create(Class::Rechteck, "r");
        world
            .call_method(r, "eckensetzen", &[Value::Int(-40), Value::Int(30), Value::Int(40), Value::Int(10)])
            .unwrap();
        world.call_method(r, "verschieben", &[Value::Int(5), Value::Int(0)]).unwrap();
        assert_eq!(world.get_prop(r, "links").unwrap(), Value::Real(-35.0));
        assert_eq!(world.get_prop(r, "oben").unwrap(), Value::Real(30.0));
        assert_eq!(world.get_prop(r, "unten").unwrap(), Value::Real(10.0));
    }

    #[test]
    fn circle_radius_and_center() {
        let mut world = w(Dialect::Eos2);
        let k = world.create(Class::Kreis, "k");
        world.call_method(k, "radiussetzen", &[Value::Int(5)]).unwrap();
        world.call_method(k, "mittelpunktsetzen", &[Value::Int(3), Value::Int(4)]).unwrap();
        assert_eq!(world.get_prop(k, "mittex").unwrap(), Value::Real(3.0));
        assert_eq!(world.get_prop(k, "radius").unwrap(), Value::Real(5.0));
    }

    #[test]
    fn turtle_draws_segments_and_polygons() {
        let mut world = w(Dialect::Eos2);
        let t = world.create(Class::Turtle, "t");
        world.set_prop(t, "fuellart", &[Value::Enum("ausgemalt".into())]).unwrap();
        for _ in 0..4 {
            world.call_method(t, "vor", &[Value::Int(10)]).unwrap();
            world.call_method(t, "linksdrehen", &[Value::Int(90)]).unwrap();
        }
        world.set_prop(t, "fuellart", &[Value::Enum("durchsichtig".into())]).unwrap();
        let sc = world.scene();
        match &sc.nodes[0].kind {
            ShapeKind::Turtle { strokes, polygons, .. } => {
                assert_eq!(strokes.len(), 4);
                assert_eq!(polygons.len(), 1);
            }
            other => panic!("{:?}", other),
        }
    }

    #[test]
    fn group_copy_and_swallow() {
        let mut world = w(Dialect::Eos2);
        let g = world.create(Class::Gruppe, "g");
        let r = world.create(Class::Rechteck, "r");
        world.call_method(g, "kopiere", &[Value::Obj(r)]).unwrap();
        world.call_method(g, "schlucke", &[Value::Obj(r)]).unwrap();
        // das Original wird nur noch über die Gruppe gezeichnet
        let sc = world.scene();
        assert_eq!(sc.nodes.len(), 1);
        match &sc.nodes[0].kind {
            ShapeKind::Group { children } => assert_eq!(children.len(), 2),
            other => panic!("{:?}", other),
        }
        assert!(world.call_method(g, "kopiere", &[Value::Obj(g)]).is_err());
    }

    #[test]
    fn pivot_depends_on_dialect() {
        // Dreieck: Schwerpunkt und Bounding-Box-Mitte unterscheiden sich
        let tri = |d| {
            let mut world = w(d);
            let t = world.create(Class::Dreieck, "t");
            world.call_method(t, "eckensetzen", &[0.into(), 0.into(), 6.into(), 0.into(), 0.into(), 6.into()]).unwrap();
            world.pivot_world(t)
        };
        let a = tri(Dialect::Eos1);
        let b = tri(Dialect::Eos2);
        assert!((a.0 - 3.0).abs() < 1e-9);
        assert!((b.0 - 2.0).abs() < 1e-9);
    }

    impl From<i64> for Value {
        fn from(v: i64) -> Self {
            Value::Int(v)
        }
    }

    #[test]
    fn unknown_member_is_an_error() {
        let mut world = w(Dialect::Eos2);
        let r = world.create(Class::Rechteck, "r");
        assert!(world.call_method(r, "fliegen", &[]).is_err());
        assert!(world.get_prop(r, "gibtsnicht").is_err());
    }
}
