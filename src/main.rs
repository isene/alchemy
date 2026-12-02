//! alchemy — a chemistry bench in the terminal.
//!
//! Four glasses on a bench. Pour things in from the shelf, light the
//! burner, and watch: the colour of the liquid, what settles out of it,
//! what bubbles away, how warm it gets and how acid it is. None of it is
//! canned. Every reaction runs at a speed set by how crowded its
//! reactants are, and the picture is drawn from whatever is left.
//!
//! When nothing is happening, nothing runs. The app blocks on a key and
//! the chemistry only ticks while a glass still has something to do.

mod chem;
mod lessons;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use chem::{ph_word, species, Glass, Rgb, Vessel, PER_ML};
use crust::cursor::Cursor;
use crust::{style, Crust, Input, Pane};
use lessons::LESSONS;

/// Width of the panel on the right.
const INFO_W: usize = 44;
/// How often the screen follows a working bench.
const TICK_MS: u64 = 100;
/// Seconds of one tick, for the chemistry.
const DT: f64 = 0.1;
/// How many glasses stand on the bench.
const GLASSES: usize = 4;
/// Width of one glass's place on the bench.
const SLOT: usize = 15;
/// How tall a glass is drawn, in rows.
const GH: usize = 12;
/// Rows of vapour space above the glasses.
const VAP: usize = 2;

/// One thing on the shelf: how much of it a single measure is, and how
/// much water comes with it. A solution brings its water; a powder does
/// not.
struct Item {
    key: &'static str,
    label: &'static str,
    mmol: f64,
    ml: f64,
}

const fn sol(key: &'static str, label: &'static str) -> Item { Item { key, label, mmol: 10.0, ml: 10.0 } }
const fn pow(key: &'static str, label: &'static str) -> Item { Item { key, label, mmol: 5.0, ml: 0.0 } }
const fn drop_(key: &'static str, label: &'static str) -> Item { Item { key, label, mmol: 0.05, ml: 0.0 } }

static SHELF: &[(&str, &[Item])] = &[
    ("Water and such", &[
        Item { key: "H2O", label: "water", mmol: 0.0, ml: 15.0 },
        sol("starch", "starch water"),
        sol("sugar", "sugar"),
        Item { key: "H2O2", label: "hydrogen peroxide", mmol: 40.0, ml: 10.0 },
    ]),
    ("Acids", &[
        sol("HCl", "hydrochloric acid"),
        sol("H2SO4", "sulfuric acid"),
        sol("HNO3", "nitric acid"),
        sol("AcOH", "vinegar"),
    ]),
    ("Bases", &[
        sol("NaOH", "caustic soda"),
        sol("KOH", "caustic potash"),
        sol("NH3", "ammonia"),
        sol("CaOH2", "limewater"),
    ]),
    ("Salts", &[
        sol("NaCl", "table salt"),
        sol("KCl", "potassium chloride"),
        sol("KNO3", "saltpetre"),
        sol("NaNO3", "sodium nitrate"),
        sol("Na2CO3", "washing soda"),
        sol("NaHCO3", "baking soda"),
        sol("Na2SO4", "sodium sulfate"),
        sol("CaCl2", "calcium chloride"),
        pow("CaCO3", "chalk"),
    ]),
    ("Salts with a colour", &[
        sol("CuSO4", "copper sulfate"),
        pow("CuSO4d", "copper sulfate, baked dry"),
        sol("CuCl2", "copper chloride"),
        sol("FeCl3", "iron chloride"),
        sol("KMnO4", "permanganate"),
        sol("K2Cr2O7", "dichromate"),
        pow("CoCl2d", "cobalt chloride, dry"),
        sol("NiSO4", "nickel sulfate"),
    ]),
    ("Salts for the tests", &[
        sol("AgNO3", "silver nitrate"),
        sol("BaCl2", "barium chloride"),
        sol("BaNO3", "barium nitrate"),
        sol("PbNO3", "lead nitrate"),
        sol("KI", "potassium iodide"),
        sol("NaI", "sodium iodide"),
        sol("Na2S2O3", "hypo"),
        sol("SrCl2", "strontium chloride"),
        sol("LiCl", "lithium chloride"),
    ]),
    ("Metals", &[
        pow("Cu", "copper"),
        pow("Zn", "zinc"),
        pow("Fe", "iron"),
        pow("Mg", "magnesium"),
        pow("Al", "aluminium"),
        pow("Na", "sodium"),
    ]),
    ("Powders and fuels", &[
        pow("S", "sulfur"),
        pow("C", "charcoal"),
        pow("I2", "iodine"),
        pow("Pred", "red phosphorus"),
        pow("KClO3", "potassium chlorate"),
        pow("Fe2O3", "iron oxide"),
    ]),
    ("Indicators", &[
        drop_("litmus", "litmus"),
        drop_("phen", "phenolphthalein"),
        drop_("uni", "universal indicator"),
        drop_("cabbage", "red cabbage juice"),
    ]),
    ("For the clock", &[
        sol("KIO3", "potassium iodate"),
        Item { key: "MA", label: "malonic acid", mmol: 50.0, ml: 10.0 },
        Item { key: "MnSO4", label: "manganese sulfate", mmol: 1.0, ml: 5.0 },
    ]),
];

const HELP: &str = "\
 alchemy — a chemistry bench

 ← →  or 1-4   pick a glass
 SPACE         the shelf: pour something in
 w             wash the glass out
 v             swap the glass: tube, beaker, flask
 h             the burner, on and off
 t             a flame test: dip the wire and hold it in the flame
 s             the safety screen, up or down

 x             the experiments
 Ctrl+A        ask Claude about the bench
 n             the next experiment
 ?             this
 q             quit

 The panel on the right names everything in the glass you have picked,
 how warm it is and how acid it is. Every reaction you see runs at a
 speed set by how crowded it is, so a thin solution takes its time.

 Nothing runs while nothing is happening. The moment the bench settles,
 alchemy blocks and waits for you.

 press any key";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("alchemy — a chemistry bench in the terminal (Fe2O3 suite)");
        println!();
        println!("Usage: alchemy [--find EXPERIMENT]   (open on an experiment, as x does)");
        println!("       alchemy --png FILE [--find EXPERIMENT] [--size 120x50]");
        println!();
        println!("  EXPERIMENT  its name or a reagent: \"iodine clock\", \"flame test\", \"silver chloride\"");
        println!("  --png       write the bench at the end of the experiment to a PNG and exit");
        println!();
        println!("Four glasses, a shelf of reagents and a burner. Pour things together and");
        println!("watch the colour, the precipitate, the bubbles, the heat and the pH. Ten");
        println!("experiments run from a blue solution to a clock that swings blue and clear.");
        println!("Progress is kept in ~/.alchemy/. Press ? inside for every key.");
        return;
    }
    if args.iter().any(|a| a == "-v" || a == "--version") {
        println!("alchemy {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--png") {
        std::process::exit(png(&args, args.get(i + 1)));
    }

    let mut app = App::new();
    if let Some(q) = flag(&args, "--find") {
        match lessons::find(q) {
            Some(n) => app.mode = n,
            None => app.note = Some(format!("No experiment called {}", q.trim())),
        }
    }
    Crust::init();
    Crust::set_app_identity("Alchemy");
    Crust::clear_screen();
    app.render();
    loop {
        let key = if app.working() { Input::getchr_ms(TICK_MS) } else { Input::getchr(None) };
        if let Some(k) = key {
            if app.key(&k) { break; }
        }
        app.tick();
        app.render();
    }
    app.save();
    app.hide_picture();
    Crust::cleanup();
}

struct App {
    bench: Vec<Vessel>,
    cur: usize,
    /// 0 is free play; 1 and up are the experiments.
    mode: usize,
    done: Vec<bool>,
    note: Option<String>,
    /// The flame test showing right now, and when it burns out.
    flame: Option<(Rgb, &'static str, Instant)>,
    /// The safety screen. Down is how everyone starts, which is the whole
    /// trouble.
    screen: bool,
    /// Set when a flash went off with your face over it.
    blind: Option<Instant>,
    frame: u64,
    shown: [String; 2],
    rows: Vec<String>,
    dirty: bool,
    /// The bench as a picture, where the terminal shows images.
    pixels: Option<glow::Display>,
}

impl App {
    fn new() -> App {
        let mode = std::fs::read_to_string(dir().join("mode")).ok()
            .and_then(|s| s.trim().parse().ok()).filter(|&m| m <= LESSONS.len()).unwrap_or(1);
        App {
            bench: (0..GLASSES).map(|i| Vessel::new(if i == 3 { Glass::Beaker } else { Glass::Tube })).collect(),
            cur: 0,
            mode,
            done: lessons::load_done(&dir().join("done")),
            note: None,
            flame: None,
            screen: false,
            blind: None,
            frame: 0,
            shown: Default::default(),
            rows: Vec::new(),
            dirty: true,
            pixels: None,
        }
    }

    fn save(&self) {
        let _ = std::fs::create_dir_all(dir());
        let _ = std::fs::write(dir().join("mode"), self.mode.to_string());
        lessons::save_done(&dir().join("done"), &self.done);
    }

    /// True while anything on the bench still has something to do.
    fn working(&self) -> bool {
        self.blind.is_some() || self.flame.is_some() || self.bench.iter().any(|v| v.busy())
    }

    fn tick(&mut self) {
        if let Some(when) = self.blind {
            if when.elapsed() > Duration::from_secs(4) {
                self.blind = None;
                self.note = Some("Eighteen minutes, in the real thing, before the sight came back. \
                                  Press s for the screen.".into());
            }
            self.frame += 1;
            self.dirty = true;
            return;
        }
        if let Some((_, _, out)) = self.flame {
            if Instant::now() > out { self.flame = None; }
            self.dirty = true;
        }
        let mut banged = false;
        for v in &mut self.bench {
            if !v.busy() { continue; }
            for e in v.step(DT) {
                if e.bang { banged = true; }
                self.note = Some(e.says);
            }
            self.dirty = true;
        }
        if banged && !self.screen && self.blind.is_none() {
            self.blind = Some(Instant::now());
        }
        self.frame += 1;
        if self.mode > 0 && !self.done[self.mode] {
            let lesson = &LESSONS[self.mode - 1];
            if self.bench.iter().any(|v| (lesson.done)(v)) {
                self.done[self.mode] = true;
                self.note = Some(format!("Experiment {} done: {}. Press n for the next one.",
                                         self.mode, lesson.title));
                self.save();
            }
        }
    }

    // ── Keys ───────────────────────────────────────────────────────────

    /// True to quit.
    fn key(&mut self, k: &str) -> bool {
        self.dirty = true;
        if self.blind.is_some() { return false; }
        match k {
            "q" => return true,
            "LEFT" => self.cur = (self.cur + GLASSES - 1) % GLASSES,
            "RIGHT" => self.cur = (self.cur + 1) % GLASSES,
            "1" | "2" | "3" | "4" => self.cur = k.parse::<usize>().unwrap() - 1,
            " " | "ENTER" => self.shelf(),
            "w" => { self.bench[self.cur].empty(); self.note = Some("washed out".into()); }
            "v" => {
                let g = self.bench[self.cur].glass.next();
                self.bench[self.cur] = Vessel::new(g);
                self.note = Some(format!("a {} now", g.name()));
            }
            "h" => {
                let on = !self.bench[self.cur].burner;
                self.bench[self.cur].burner = on;
                self.note = Some(if on { "the burner is lit".into() } else { "burner off".to_string() });
            }
            "t" => self.flame_test(),
            "s" => {
                self.screen = !self.screen;
                self.note = Some(if self.screen { "the safety screen is up".into() }
                                 else { "the screen is down; nothing between you and the glass".to_string() });
            }
            "x" => self.pick_experiment(),
            "n" => {
                self.mode = if self.mode >= LESSONS.len() { 0 } else { self.mode + 1 };
                self.note = None;
                self.save();
            }
            "?" => self.popup(&crust::key_help(HELP), 66),
            "C-A" => self.claude(),
            _ => {}
        }
        false
    }

    /// Ctrl+A, as in every Fe2O3 app: a Claude session about the bench,
    /// the picked glass first, with the experiment.
    fn claude(&mut self) {
        let mut ctx = format!(
            "{}\n\nThe picked glass, as the side panel shows it:\n{}\n",
            crust::strip_ansi(&self.shown[0]),
            crust::strip_ansi(&self.info(60, 60)),
        );
        let (cur, mode) = (self.cur, self.mode);
        // The other glasses without the experiment's text, said once above.
        self.mode = 0;
        for i in (0..GLASSES).filter(|&i| i != cur && !self.bench[i].is_empty()) {
            self.cur = i;
            ctx.push_str(&format!("\nAnother glass:\n{}\n", crust::strip_ansi(&self.info(60, 60))));
        }
        (self.cur, self.mode) = (cur, mode);
        self.hide_picture();
        let intro = "I am in alchemy, my chemistry bench app: I pour reagents together and watch what happens.";
        if !crust::claude_session("Alchemy", intro, &ctx) {
            self.note = Some("claude is not on the PATH".into());
        }
        self.redraw();
    }

    fn flame_test(&mut self) {
        match self.bench[self.cur].flame() {
            Some((rgb, what)) => {
                self.flame = Some((rgb, what, Instant::now() + Duration::from_secs(4)));
                self.note = Some(what.to_string());
            }
            None => self.note = Some("nothing in there paints a flame".into()),
        }
    }

    /// The shelf: pick a group, then pick what to pour in.
    fn shelf(&mut self) {
        let groups: Vec<String> = SHELF.iter().map(|(name, items)| format!(" {name}  ({})", items.len())).collect();
        let g = self.menu("The shelf", &groups);
        // Put the bench back before the second menu opens over it.
        self.redraw();
        self.render();
        let Some(g) = g else { return };
        let items = SHELF[g].1;
        let lines: Vec<String> = items.iter().map(|i| {
            let f = species(i.key).map(|s| s.formula).unwrap_or("");
            format!(" {:<26} {}", i.label, f)
        }).collect();
        let n = self.menu(SHELF[g].0, &lines);
        self.redraw();
        let Some(n) = n else { return };
        let item = &items[n];
        let v = &mut self.bench[self.cur];
        if item.ml > 0.0 { v.add("H2O", item.ml * PER_ML); }
        if item.mmol > 0.0 { v.add(item.key, item.mmol); }
        self.note = Some(match species(item.key) {
            Some(sp) => sp.note.to_string(),
            None => format!("{} in", item.label),
        });
    }

    fn pick_experiment(&mut self) {
        self.hide_picture();
        let mut lines = vec![" Free play  (no goal, the whole shelf)".to_string()];
        for (i, l) in LESSONS.iter().enumerate() {
            let tick = if self.done[i + 1] { "✓" } else { " " };
            lines.push(format!(" {tick} {}. {}", i + 1, l.title));
        }
        let mut p = self.lower_right(60, lines.len() as u16 + 2);
        p.pane.index = self.mode;
        if let Some(n) = p.modal(&lines.join("\n")) {
            self.mode = n;
            self.note = None;
            self.save();
        }
        self.redraw();
    }

    fn menu(&mut self, title: &str, lines: &[String]) -> Option<usize> {
        self.hide_picture();
        let w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(20).max(title.len()) + 4;
        let mut p = self.lower_right(w as u16, lines.len() as u16 + 2);
        p.pane.border_fg = Some(109);
        p.modal(&lines.join("\n"))
    }

    fn popup(&mut self, text: &str, w: u16) {
        self.hide_picture();
        let (cols, rows) = Crust::terminal_size();
        let h = (text.lines().count() as u16 + 2).min(rows.saturating_sub(2));
        let w = w.min(cols.saturating_sub(4));
        let mut p = Pane::new(cols.saturating_sub(w).max(1), rows.saturating_sub(h).max(1), w, h, 252, 235);
        p.border = true;
        p.scroll = false;
        p.set_text(text);
        p.full_refresh();
        let _ = Input::getchr(None);
        self.redraw();
    }

    /// A bordered popup in the lower right, the way the rest of the suite
    /// does it.
    fn lower_right(&self, w: u16, h: u16) -> crust::Popup {
        let (cols, rows) = Crust::terminal_size();
        let w = w.min(cols.saturating_sub(4));
        let h = h.min(rows.saturating_sub(2));
        let mut p = crust::Popup::new(cols.saturating_sub(w).max(1), rows.saturating_sub(h).max(1), w, h, 252, 235);
        p.pane.scroll = true;
        p
    }

    fn redraw(&mut self) {
        self.hide_picture();
        Crust::clear_screen();
        self.shown = Default::default();
        self.rows.clear();
        self.dirty = true;
    }

    // ── Drawing ────────────────────────────────────────────────────────

    fn render(&mut self) {
        let (cols, rows) = Crust::terminal_size();
        let (cols, rows) = (cols as usize, rows as usize);
        let bw = cols.saturating_sub(INFO_W).max(24);
        let bh = rows.saturating_sub(1).max(6);

        let head = self.header(cols);
        if head != self.shown[0] {
            let mut p = Pane::new(1, 1, cols as u16, 1, 255, 236);
            p.wrap = false;
            p.scroll = false;
            p.set_text(&head);
            p.refresh();
            self.shown[0] = head;
        }

        let pixels = self.pixels.get_or_insert_with(glow::Display::new).supported();
        if self.dirty {
            let lines = self.bench_lines(bw, bh, pixels);
            if self.rows.len() != lines.len() { self.rows = vec![String::new(); lines.len()]; }
            let mut frame = String::new();
            for (i, line) in lines.into_iter().enumerate() {
                if line != self.rows[i] {
                    frame.push_str(&Cursor::at(1, i as u16 + 2));
                    frame.push_str(&line);
                    self.rows[i] = line;
                }
            }
            if !frame.is_empty() {
                use std::io::Write;
                let mut out = std::io::stdout();
                let _ = out.write_all(frame.as_bytes());
                let _ = out.flush();
            }
            if pixels && self.blind.is_none() {
                let canvas = self.bench_canvas(bh, None);
                let (first, _) = self.picture_rows(bh);
                let left = bw.saturating_sub(SLOT * GLASSES) / 2;
                if let Some(d) = self.pixels.as_mut() {
                    d.swap_canvas(&canvas, left as u16 + 1, first as u16 + 2);
                }
            } else {
                self.hide_picture();
            }
            self.dirty = false;
        }

        let info = self.info(cols - bw, bh);
        if info != self.shown[1] {
            let mut p = Pane::new(bw as u16 + 1, 2, (cols - bw) as u16, bh as u16, 252, 234);
            p.wrap = true;
            p.scroll = false;
            p.set_text(&info);
            p.refresh();
            self.shown[1] = info;
        }
    }

    fn header(&self, cols: usize) -> String {
        let title = if self.mode == 0 {
            "Free play".to_string()
        } else {
            let tick = if self.done[self.mode] { " ✓" } else { "" };
            format!("Experiment {}: {}{tick}", self.mode, LESSONS[self.mode - 1].title)
        };
        let mut facts = vec![style::bold("alchemy"), title];
        if self.screen { facts.push(style::fg("screen up", 46)); }
        else { facts.push(style::fg("screen down", 208)); }
        let keys = "SPACE shelf   h burner   t flame   w wash   x tasks   ? help   q quit";
        let version = crust::version_tag("alchemy", env!("CARGO_PKG_VERSION"));
        let width = |s: &str| crust::strip_ansi(s).chars().count();
        let right = width(keys) + 3 + width(&version);
        let mut left = format!(" {}", facts.join("   "));
        while facts.len() > 1 && width(&left) + right + 2 > cols {
            facts.pop();
            left = format!(" {}", facts.join("   "));
        }
        let pad = cols.saturating_sub(width(&left) + right).max(1);
        format!("{left}{}{keys}   {version}", " ".repeat(pad))
    }

    /// The bench, one string per row, ANSI and all.
    fn bench_lines(&self, bw: usize, bh: usize, pixels: bool) -> Vec<String> {
        if let Some(_) = self.blind { return self.blind_lines(bw, bh); }
        let block = VAP + GH + 3;
        let top = (bh.saturating_sub(block)) / 2;
        let left = (bw.saturating_sub(SLOT * GLASSES)) / 2;
        let mut out = vec![String::new(); bh];

        for (i, v) in self.bench.iter().enumerate() {
            let cells = self.glass_cells(v, i, pixels);
            for (r, row) in cells.into_iter().enumerate() {
                let y = top + r;
                if y >= bh { break; }
                if out[y].is_empty() { out[y] = " ".repeat(left); }
                out[y].push_str(&row);
            }
        }
        // A flame test burns above the bench; in the picture it is drawn there.
        if let (Some((rgb, _, _)), false) = (self.flame, pixels) {
            let torch = "▲▲▲";
            let y = top.saturating_sub(1);
            let pad = left + self.cur * SLOT + SLOT / 2 - 1;
            out[y] = format!("{}{}", " ".repeat(pad), style::rgb(torch, Some(rgb), None, "b"));
        }
        // The line under the bench: what just happened.
        if let Some(note) = &self.note {
            let y = (top + block + 1).min(bh - 1);
            let text: String = note.chars().take(bw.saturating_sub(4)).collect();
            out[y] = format!("  {}", style::fg(&text, 250));
        }
        for row in out.iter_mut() {
            let w = crust::strip_ansi(row).chars().count();
            if w < bw { row.push_str(&" ".repeat(bw - w)); }
        }
        out
    }

    /// Eighteen minutes, told in four seconds.
    fn blind_lines(&self, bw: usize, bh: usize) -> Vec<String> {
        let mut out = vec![" ".repeat(bw); bh];
        let since = self.blind.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
        let words: &[&str] = if since < 0.6 {
            &[]
        } else if since < 2.0 {
            &["It smelled of burnt hair."]
        } else {
            &["It smelled of burnt hair.", "", "You cannot see. It is completely black."]
        };
        for (n, w) in words.iter().enumerate() {
            if w.is_empty() { continue; }
            let y = bh / 2 + n;
            let x = (bw.saturating_sub(w.chars().count())) / 2;
            if y < bh { out[y] = format!("{}{}{}", " ".repeat(x), style::fg(w, 240), " ".repeat(bw - x - w.chars().count())); }
        }
        if since < 0.25 {
            let flash = self.bench.iter().map(|v| v.flare_rgb).next().unwrap_or((255, 255, 255));
            for row in out.iter_mut() { *row = style::rgb(&" ".repeat(bw), None, Some(flash), ""); }
        }
        out
    }

    /// One glass drawn as a column of rows, each already padded to SLOT.
    /// With `pixels` the glass itself is left blank for the picture, and
    /// only the label is text.
    fn glass_cells(&self, v: &Vessel, i: usize, pixels: bool) -> Vec<String> {
        let mut rows: Vec<String> = Vec::with_capacity(VAP + GH + 3);
        let picked = i == self.cur;
        if pixels {
            rows.resize(VAP + GH + 1, " ".repeat(SLOT));
            let name = format!("{} {}", i + 1, v.glass.name());
            let label = if picked { style::fb(&format!(" {name} "), 232, 250) } else { style::fg(&name, 244) };
            rows.push(fit(&format!("{}{label}", " ".repeat((SLOT - name.chars().count() - 2) / 2)), SLOT));
            rows.push(" ".repeat(SLOT));
            return rows;
        }
        let wall = if picked { 231u8 } else { 246u8 };
        let inner = |r: usize| -> usize {
            match v.glass {
                Glass::Tube => 4,
                Glass::Beaker => 9,
                Glass::Flask => if r < 3 { 3 } else { (3 + (r - 2) * 2).min(11) },
            }
        };
        let widest = (0..GH).map(inner).max().unwrap_or(4);
        let pad = |w: usize| (SLOT - w) / 2;

        // Vapour over the glass.
        for r in 0..VAP {
            let line = match v.vapour() {
                Some(rgb) if v.volume() > 0.1 || v.temp > 40.0 => {
                    let w = inner(0);
                    let puff: String = (0..w).map(|c| if self.noise(i, r, c) % 3 == 0 { '░' } else { ' ' }).collect();
                    format!("{}{}", " ".repeat(pad(w)), style::rgb(&puff, Some(rgb), None, ""))
                }
                _ => String::new(),
            };
            rows.push(fit(&line, SLOT));
        }

        // The glass itself.
        let liquid = v.liquid_rgb();
        // The bottom row is the rim, so the inside of the glass is one
        // row shorter than the glass.
        let deep = GH - 1;
        let level = (v.level() * deep as f64).round() as usize;
        let grit = v.settled().map(|(rgb, amount)| (rgb, ((amount * 0.15).ceil() as usize).clamp(1, deep)));
        let hot = v.temp > 60.0;
        for r in 0..GH {
            let w = inner(r);
            let from_bottom = (deep - 1).saturating_sub(r);
            let wet = r < deep && from_bottom < level;
            let in_grit = r < deep && grit.map(|(_, h)| from_bottom < h).unwrap_or(false);
            let body: String = if v.flare > 0.0 {
                style::rgb(&" ".repeat(w), None, Some(v.flare_rgb), "")
            } else if in_grit {
                let (rgb, _) = grit.unwrap();
                style::rgb(&"▒".repeat(w), Some(pale(rgb)), Some(rgb), "")
            } else if wet {
                let bg = liquid.unwrap_or((198, 222, 236));
                let face: String = (0..w).map(|c| {
                    if v.fizz > 1e-3 && self.noise(i, r, c) % 7 == 0 { '∘' } else { ' ' }
                }).collect();
                style::rgb(&face, Some(pale(bg)), Some(bg), "")
            } else {
                " ".repeat(w)
            };
            let (l, rr) = if r == GH - 1 {
                (style::rgb("╰", Some(rgb_of(wall)), None, ""), style::rgb("╯", Some(rgb_of(wall)), None, ""))
            } else {
                (style::rgb("│", Some(rgb_of(wall)), None, ""), style::rgb("│", Some(rgb_of(wall)), None, ""))
            };
            let floor = if r == GH - 1 {
                style::rgb(&"─".repeat(w), Some(rgb_of(wall)), None, "")
            } else { body };
            rows.push(fit(&format!("{}{l}{floor}{rr}", " ".repeat(pad(w + 2))), SLOT));
        }

        // The burner.
        let flame = if v.burner {
            let shapes = ["ʌʌʌ", "ʌVʌ", "Vʌ V"];
            let s = shapes[(self.frame / 2) as usize % shapes.len()];
            let c = if hot { (255, 170, 40) } else { (120, 160, 240) };
            format!("{}{}", " ".repeat(pad(3)), style::rgb(s, Some(c), None, "b"))
        } else { String::new() };
        rows.push(fit(&flame, SLOT));

        // The label.
        let name = format!("{} {}", i + 1, v.glass.name());
        let label = if picked { style::fb(&format!(" {name} "), 232, 250) } else { style::fg(&name, 244) };
        rows.push(fit(&format!("{}{label}", " ".repeat(pad(name.chars().count() + 2))), SLOT));
        let _ = widest;
        rows.push(" ".repeat(SLOT));
        rows
    }

    // ── The bench as a picture ─────────────────────────────────────────

    /// Take the picture down. render puts it back on the next dirty frame.
    fn hide_picture(&mut self) {
        if let Some(d) = self.pixels.as_mut() { d.clear_all(); }
    }

    /// The bench lines the picture covers: the first one, and how many.
    /// The torch row above the glasses, the vapour, the glasses and the
    /// burner row; the labels below stay text.
    fn picture_rows(&self, bh: usize) -> (usize, usize) {
        let top = bh.saturating_sub(VAP + GH + 3) / 2;
        let first = top.saturating_sub(1);
        (first, top + VAP + GH + 1 - first)
    }

    /// The four glasses as a picture, see-through where nothing is drawn,
    /// for cells of `cell` pixels.
    fn bench_canvas(&self, bh: usize, cell: Option<(u16, u16)>) -> glow::Canvas {
        let top = bh.saturating_sub(VAP + GH + 3) / 2;
        let (first, rows) = self.picture_rows(bh);
        let mut c = glow::Canvas::sized((SLOT * GLASSES) as u16, rows as u16, cell);
        c.see_through();
        let (cw, ch) = (c.cell_w(), c.cell_h());
        self.paint(&mut c, 0.0, (top + VAP - first) as f64 * ch, (cw, ch, 1.0));
        c
    }

    /// The bench filling `cols` × `rows` cells of 10 × 20 pixels, on
    /// black, for `--png`: the same picture as big as fits, centred.
    fn poster(&self, cols: u16, rows: u16) -> glow::Canvas {
        let mut c = glow::Canvas::with_cell(cols, rows, (10, 20));
        // The picture's own size in those cells: the flame-test row, the
        // vapour, the glasses and the burner row.
        let (w, h) = ((SLOT * GLASSES) as f64 * 10.0, (VAP + GH + 2) as f64 * 20.0);
        let k = (c.w as f64 / w).min(c.h as f64 / h) * 0.94;
        let (x0, y0) = ((c.w as f64 - w * k) / 2.0, (c.h as f64 - h * k) / 2.0);
        self.paint(&mut c, x0, y0 + (VAP + 1) as f64 * 20.0 * k, (10.0 * k, 20.0 * k, k));
        c
    }

    /// The glasses with the first one's place starting at `x0` and the
    /// mouths at `mouth`, then the flame test over the picked one. `size`
    /// is a cell's width and height and how many pixels make one of the
    /// picture's own pixels.
    fn paint(&self, c: &mut glow::Canvas, x0: f64, mouth: f64, size: (f64, f64, f64)) {
        let (cw, ch, _) = size;
        for (i, v) in self.bench.iter().enumerate() {
            let cx = x0 + (i as f64 + 0.5) * SLOT as f64 * cw;
            self.draw_glass(c, v, i, cx, mouth, size);
        }
        if let Some((rgb, _, _)) = self.flame {
            let cx = x0 + (self.cur as f64 + 0.5) * SLOT as f64 * cw;
            flame(c, cx, mouth - ch * 0.4, ch * 1.6, cw * 1.4, rgb, self.frame);
        }
    }

    /// One glass at centre `cx` with its mouth at `mouth`: the walls, what
    /// is in it, the bubbles, the vapour over it and the burner under it.
    fn draw_glass(&self, c: &mut glow::Canvas, v: &Vessel, i: usize, cx: f64, mouth: f64, size: (f64, f64, f64)) {
        // `u` pixels make one of the picture's own: 1 on the terminal,
        // more in a larger picture, so walls and bubbles grow with it.
        let (cw, ch, u) = size;
        let picked = i == self.cur;
        let wall = if picked { (235, 235, 235) } else { (150, 150, 150) };
        let height = GH as f64 * ch - 2.0 * u;
        let floor = mouth + height;
        // Half the inside width at `t`, 0 at the mouth and 1 at the floor.
        let half = |t: f64| -> f64 {
            match v.glass {
                Glass::Tube => 2.0 * cw,
                Glass::Beaker => 4.5 * cw,
                Glass::Flask => if t < 0.25 { 1.5 * cw } else { 1.5 * cw + 4.0 * cw * (t - 0.25) / 0.75 },
            }
        };
        let hw_at = |y: f64| -> f64 {
            let hw = half(((y - mouth) / height).clamp(0.0, 1.0));
            match v.glass {
                // A tube's floor is round.
                Glass::Tube if y > floor - 2.0 * cw => {
                    let r = 2.0 * cw;
                    let dy = y - (floor - r);
                    (r * r - dy * dy).max(0.0).sqrt()
                }
                _ => hw,
            }
        };
        let liquid = v.liquid_rgb();
        let level = v.level() * (height - ch);
        let surface = floor - 2.0 * u - level;
        let grit = v.settled().map(|(rgb, amount)| (rgb, (amount * 0.15).ceil().clamp(1.0, (GH - 1) as f64) * ch * 0.5));
        for y in mouth.floor() as i64..=floor.ceil() as i64 {
            let yf = y as f64 + 0.5;
            let hw = hw_at(yf);
            if hw <= 0.0 || yf < mouth { continue; }
            let flat_floor = v.glass != Glass::Tube && yf > floor - 2.0 * u;
            for x in (cx - hw - 1.0).floor() as i64..=(cx + hw + 1.0).ceil() as i64 {
                let dx = (x as f64 + 0.5 - cx).abs();
                if dx > hw { continue; }
                if flat_floor || dx > hw - 2.0 * u {
                    c.blend(x, y, wall, 1.0);
                    continue;
                }
                let mut painted = false;
                if v.flare > 0.0 {
                    c.blend(x, y, v.flare_rgb, 1.0);
                    painted = true;
                } else {
                    if let Some((rgb, gh)) = grit {
                        // The grains are the picture's own pixels, at any size.
                        let (gx, gy) = ((x as f64 / u) as usize, (y as f64 / u) as usize);
                        let bump = (self.noise(i, 0, gx) % 5) as f64 * u;
                        if yf > floor - 2.0 * u - gh - bump {
                            let k = 0.8 + (self.noise(i, gy, gx) % 40) as f64 / 100.0;
                            c.blend(x, y, scale(rgb, k), 1.0);
                            painted = true;
                        }
                    }
                    if !painted && level > 0.5 * u {
                        // The meniscus climbs the wall a little.
                        let climb = if hw - dx < 6.0 * u { (6.0 * u - (hw - dx)) * 0.5 } else { 0.0 };
                        if yf >= surface - climb {
                            let base = liquid.unwrap_or((198, 222, 236));
                            let depth = ((yf - surface) / (floor - surface).max(1.0)).clamp(0.0, 1.0);
                            c.blend(x, y, scale(base, 1.0 - 0.15 * depth), 0.92);
                            painted = true;
                        }
                    }
                }
                // A highlight down the left wall of whatever is in the glass.
                if painted && (x as f64) < cx && dx > hw - 6.0 * u && dx < hw - 3.0 * u {
                    c.blend(x, y, (255, 255, 255), 0.22);
                }
            }
        }
        // Bubbles rising through the liquid.
        if v.fizz > 1e-3 && level > 4.0 * u {
            let n = (level / ch * 2.5).ceil() as usize;
            for k in 0..n {
                let r = self.noise(i, k + 7, 3);
                let by = floor - 4.0 * u - ((r >> 8) % 1000) as f64 / 1000.0 * (level - 6.0 * u);
                let hw = hw_at(by) - 5.0 * u;
                if hw <= 2.0 * u { continue; }
                let bx = cx - hw + (r % 1000) as f64 / 1000.0 * 2.0 * hw;
                for t in 0..(u.round() as usize).max(1) {
                    c.ring(bx, by, 2.2 * u - t as f64, (255, 255, 255), 0.75);
                }
            }
        }
        // Vapour over the mouth.
        if let Some(rgb) = v.vapour() {
            if v.volume() > 0.1 || v.temp > 40.0 {
                let hw = half(0.0);
                let reach = VAP as f64 * ch;
                for k in 0..5 {
                    let r = self.noise(i, 90 + k, 1);
                    let px = cx - hw + (r % 1000) as f64 / 1000.0 * 2.0 * hw;
                    let rise = ((r >> 10) % 1000) as f64 / 1000.0 * (reach - 8.0 * u);
                    puff(c, px, mouth - 6.0 * u - rise, (5.0 + (k % 3) as f64 * 2.0) * u, rgb, 0.35 * (1.0 - rise / reach));
                }
            }
        }
        // The burner under the glass.
        if v.burner {
            let rgb = if v.temp > 60.0 { (255, 170, 40) } else { (120, 160, 240) };
            flame(c, cx, floor + ch - u, ch * 1.15, cw * 1.6, rgb, self.frame + i as u64 * 3);
        }
    }

    /// A cheap repeatable scatter, so bubbles and vapour move without a
    /// random number generator and without allocating.
    fn noise(&self, glass: usize, row: usize, col: usize) -> u64 {
        let mut x = self.frame / 2 + (glass as u64) * 7919 + (row as u64) * 104729 + (col as u64) * 15485863;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    }

    /// The panel on the right: what is in the glass you have picked.
    fn info(&self, w: usize, h: usize) -> String {
        let v = &self.bench[self.cur];
        let mut out: Vec<String> = Vec::new();
        let rule = "─".repeat(w.saturating_sub(2));

        out.push(format!(" {}", style::bold(&format!("{} {}", self.cur + 1, v.glass.name()))));
        let ph = v.ph();
        out.push(format!(" {:.0} mL   {:.0} °C   pH {:.1} {}", v.volume(), v.temp, ph, ph_word(ph)));
        out.push(format!(" {}", style::fg(&rule, 238)));

        if v.is_empty() {
            out.push(style::fg(" empty. SPACE opens the shelf.", 245));
        } else {
            for (sp, mmol) in v.contents().into_iter().take(9) {
                let colour = sp.rgb.map(|c| style::rgb("■", Some(c), None, "")).unwrap_or_else(|| " ".into());
                out.push(format!(" {colour} {:<17}{:>7} {:>4.1} mmol", trim(sp.name, 17), sp.formula, mmol));
            }
            if v.volume() > 0.1 {
                out.push(format!("   {:<17}{:>7} {:>4.0} mL", "water", "H₂O", v.volume()));
            }
        }

        out.push(String::new());
        out.push(format!(" {}", style::bold("What you see")));
        for line in self.seen(v) { out.push(format!("   {line}")); }

        if let Some((_, what, _)) = self.flame {
            out.push(String::new());
            out.push(format!(" {}", style::bold("In the flame")));
            out.push(format!("   {what}"));
        }

        if let Some((sp, _)) = v.contents().first() {
            out.push(String::new());
            for l in wrap(sp.note, w.saturating_sub(3)) { out.push(format!(" {}", style::fg(&l, 109))); }
        }

        if self.mode > 0 {
            let lesson = &LESSONS[self.mode - 1];
            let used = out.len() + 5;
            out.push(String::new());
            out.push(format!(" {}", style::fg(&rule, 238)));
            out.push(format!(" {}", style::bold(lesson.goal)));
            let room = h.saturating_sub(used);
            for l in wrap(lesson.hint, w.saturating_sub(3)).into_iter().take(room) {
                out.push(format!(" {}", style::fg(&l, 245)));
            }
        }
        out.join("\n")
    }

    /// What the glass looks like, said in plain words.
    fn seen(&self, v: &Vessel) -> Vec<String> {
        let mut out = Vec::new();
        if v.is_empty() { return vec![style::fg("nothing at all", 245)]; }
        if v.blue() > 0.15 {
            out.push(style::rgb("blue black, from iodine on starch", Some((110, 130, 235)), None, ""));
        } else if let Some(rgb) = v.liquid_rgb() {
            let word = colour_word(rgb);
            out.push(format!("{} {}", style::rgb("■", Some(rgb), None, ""), format!("a {word} liquid")));
        } else if v.volume() > 0.1 {
            out.push("a clear liquid".to_string());
        }
        if let Some((rgb, amount)) = v.settled() {
            let (what, grain) = if v.volume() > 0.1 {
                ("settled on the bottom", if amount > 8.0 { "powder" } else { "grains" })
            } else {
                ("in the glass", if amount > 8.0 { "crystals" } else { "grains" })
            };
            out.push(format!("{} {} {grain} {what}", style::rgb("■", Some(rgb), None, ""), colour_word(rgb)));
        }
        if v.fizz > 1e-3 { out.push("bubbles rising".to_string()); }
        if let Some(rgb) = v.vapour() { out.push(format!("{} vapour over the liquid", style::rgb("■", Some(rgb), None, ""))); }
        if v.temp > 60.0 { out.push(style::fg("too hot to hold", 208)); }
        else if v.temp > 30.0 { out.push("warm to the touch".to_string()); }
        if out.is_empty() { out.push(style::fg("nothing worth reporting", 245)); }
        out
    }
}

// ── Pixel helpers for the picture ────────────────────────────────────

fn scale(rgb: Rgb, k: f64) -> Rgb {
    let f = |v: u8| (v as f64 * k).round().clamp(0.0, 255.0) as u8;
    (f(rgb.0), f(rgb.1), f(rgb.2))
}

/// A soft blob whose cover fades to nothing at `r`, for vapour.
fn puff(c: &mut glow::Canvas, x: f64, y: f64, r: f64, rgb: Rgb, a: f64) {
    for py in (y - r).floor() as i64..=(y + r).ceil() as i64 {
        for px in (x - r).floor() as i64..=(x + r).ceil() as i64 {
            let d = ((px as f64 + 0.5 - x).powi(2) + (py as f64 + 0.5 - y).powi(2)).sqrt() / r;
            if d < 1.0 { c.blend(px, py, rgb, a * (1.0 - d * d)); }
        }
    }
}

/// A flame standing on `base`, `height` tall and `half_w` wide at its
/// widest, in `rgb` with a paler core, flickering with `frame`.
fn flame(c: &mut glow::Canvas, cx: f64, base: f64, height: f64, half_w: f64, rgb: Rgb, frame: u64) {
    let height = height * (0.88 + 0.04 * ((frame / 2) % 4) as f64);
    let lean = ((frame / 3) % 3) as f64 - 1.0;
    let core = scale((rgb.0.max(200), rgb.1.max(200), rgb.2.max(160)), 1.0);
    for py in (base - height).floor() as i64..=base.ceil() as i64 {
        let u = ((base - (py as f64 + 0.5)) / height).clamp(0.0, 1.0);
        // Widest a third of the way up, a point at the tip.
        let w = half_w * (std::f64::consts::PI * u.powf(0.7)).sin().max(0.0);
        if w <= 0.0 { continue; }
        let mid = cx + lean * u * 1.5;
        for px in (mid - w - 1.0).floor() as i64..=(mid + w + 1.0).ceil() as i64 {
            let d = (px as f64 + 0.5 - mid).abs() / w;
            if d >= 1.0 { continue; }
            let a = (1.0 - d * d) * (1.0 - u * 0.5);
            let col = if d < 0.4 && u < 0.6 { core } else { rgb };
            c.blend(px, py, col, a);
        }
    }
}

/// The word after `name` on the command line.
fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1))
}

/// `--png FILE`: the bench at the end of the experiment `--find` names,
/// the way its hint says to do it, in the first glass, written to a file
/// with no terminal. Exits 2 when `--find` finds nothing, rather than
/// writing a picture of the wrong one.
fn png(args: &[String], out: Option<&String>) -> i32 {
    let Some(out) = out else { eprintln!("--png needs a file name"); return 2 };
    let mut app = App::new();
    app.mode = 0;
    if let Some(q) = flag(args, "--find") {
        let Some(n) = lessons::find(q) else { eprintln!("no experiment called {}", q.trim()); return 2 };
        let lesson = &LESSONS[n - 1];
        app.mode = n;
        app.bench[0] = lesson.staged();
        if lesson.flames() { app.flame_test(); }
    }
    let (cols, rows) = flag(args, "--size").and_then(|s| {
        let (a, b) = s.split_once('x')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    }).unwrap_or((120u16, 50u16));
    let c = app.poster(cols, rows);
    let title = if app.mode == 0 { "Free play" } else { LESSONS[app.mode - 1].title };
    eprintln!("{title} ({}x{} px)", c.w, c.h);
    for line in app.seen(&app.bench[0]) { eprintln!("  {}", crust::strip_ansi(&line)); }
    if let Some((_, what, _)) = app.flame { eprintln!("  flame: {what}"); }
    match std::fs::write(out, c.png()) {
        Ok(()) => 0,
        Err(e) => { eprintln!("{out}: {e}"); 1 }
    }
}

fn dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".alchemy")
}

/// Pad or cut a row of ANSI to exactly `w` printable columns.
fn fit(s: &str, w: usize) -> String {
    let have = crust::strip_ansi(s).chars().count();
    if have >= w { s.to_string() } else { format!("{s}{}", " ".repeat(w - have)) }
}

fn trim(s: &str, w: usize) -> String {
    if s.chars().count() <= w { s.to_string() } else { s.chars().take(w - 1).chain("…".chars()).collect() }
}

fn wrap(text: &str, w: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > w {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() { line.push(' '); }
        line.push_str(word);
    }
    if !line.is_empty() { out.push(line); }
    out
}

/// A lighter shade of a colour, for bubbles on top of it.
fn pale(c: Rgb) -> Rgb {
    let up = |x: u8| (x as u16 + 90).min(255) as u8;
    (up(c.0), up(c.1), up(c.2))
}

fn rgb_of(x: u8) -> Rgb { let v = if x > 250 { 235 } else { 150 }; (v, v, v) }

/// The everyday name for a colour, so the panel can say what you see.
fn colour_word(c: Rgb) -> &'static str {
    let (r, g, b) = (c.0 as i32, c.1 as i32, c.2 as i32);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max - min < 25 { return if max > 200 { "white" } else if max > 90 { "grey" } else { "black" }; }
    if b == max && r < b - 40 && g < b - 40 { return if b > 180 { "blue" } else { "deep blue" }; }
    if g == max && b > r { return "blue green"; }
    if g == max { return "green"; }
    if r == max && g > 150 && b < 120 { return "yellow"; }
    if r == max && g > 90 && b < 90 { return "orange"; }
    if r == max && b > 120 { return "purple"; }
    if r == max && g < 110 { return if r > 190 { "red" } else { "brown" }; }
    "pale"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shelf_item_is_a_real_substance() {
        for (_, items) in SHELF {
            for i in *items {
                assert!(species(i.key).is_some(), "no such substance: {}", i.key);
                assert!(i.mmol > 0.0 || i.ml > 0.0, "{} pours nothing", i.label);
            }
        }
    }

    #[test]
    fn the_shelf_can_pass_the_experiments() {
        // Every substance an experiment needs has to be reachable.
        let on_shelf = |k: &str| SHELF.iter().any(|(_, items)| items.iter().any(|i| i.key == k));
        for k in ["CuSO4", "starch", "I2", "HCl", "NaOH", "AgNO3", "NaCl", "PbNO3", "KI",
                  "CaOH2", "NaHCO3", "Cu", "H2O2", "H2SO4", "Na2S2O3", "KIO3", "MA", "MnSO4"] {
            assert!(on_shelf(k), "{k} is not on the shelf");
        }
    }

    #[test]
    fn colours_get_everyday_names() {
        assert_eq!(colour_word((0, 120, 205)), "blue");
        assert_eq!(colour_word((240, 200, 40)), "yellow");
        assert_eq!(colour_word((250, 250, 250)), "white");
        assert_eq!(colour_word((150, 70, 25)), "brown");
        assert_eq!(colour_word((40, 225, 180)), "blue green");
    }

    #[test]
    fn a_row_is_padded_to_the_slot() {
        let painted = style::rgb("ab", Some((1, 2, 3)), None, "");
        assert_eq!(crust::strip_ansi(&fit(&painted, 6)).chars().count(), 6);
    }

    #[test]
    fn the_picture_shows_the_liquid_and_the_burner_and_nothing_else() {
        let mut app = App::new();
        app.bench[0].add("H2O", 15.0 * PER_ML);
        app.bench[0].add("CuSO4", 10.0);
        app.bench[1].burner = true;
        let c = app.bench_canvas(40, Some((10, 20)));
        assert_eq!((c.w, c.h), (600, 320));
        let at = |x: usize, y: usize| { let o = (y * c.w + x) * 4; (c.rgba[o], c.rgba[o + 1], c.rgba[o + 2], c.rgba[o + 3]) };
        assert_eq!(at(2, 2).3, 0, "the corner is see-through");
        // Glass 1 sits in the first slot: liquid low in the tube is blue-ish and solid.
        let (r, g, b, a) = at(75, 270);
        assert!(a > 200 && b > r && b > 100, "liquid pixel {r} {g} {b} {a}");
        assert_eq!(at(75, 120).3, 0, "the empty part of the tube is see-through");
        // Glass 2's burner flame sits in the bottom row of its slot.
        let lit = (0..320usize).flat_map(|y| (150..300usize).map(move |x| (x, y))).filter(|&(x, y)| y > 300 && at(x, y).3 > 60).count();
        assert!(lit > 20, "only {lit} flame pixels");
    }

    #[test]
    fn the_png_shows_the_experiment_where_it_ends() {
        let mut app = App::new();
        app.bench[0] = LESSONS[7].staged();
        let c = app.poster(160, 45);
        assert_eq!((c.w, c.h), (1600, 900));
        // Low in the first glass, the iodine clock has gone blue black.
        let o = (760 * c.w + 236) * 4;
        let (r, g, b, a) = (c.rgba[o], c.rgba[o + 1], c.rgba[o + 2], c.rgba[o + 3]);
        assert!(a == 255 && b > 60 && b > r * 2 && b > g * 2, "liquid pixel {r} {g} {b} {a}");
    }

    #[test]
    fn a_fresh_bench_has_nothing_to_do() {
        let app = App::new();
        assert!(!app.working(), "an empty bench must not tick");
    }
}
