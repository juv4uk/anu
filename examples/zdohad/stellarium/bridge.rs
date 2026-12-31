// Zdohad inside Stellarium. A script of Stellarium, started by a key, leaves a word in a file; this program finds it, asks the parts of
// Zdohad and draws their answer on the sky through the Remote Control plugin of Stellarium, http on this computer only. It is written
// in Rust because a program in Anu can neither open files nor speak to another program.
//
//   rustc -O bridge.rs -o bridge.exe ;   bridge.exe FOLDER [STELLARIUM.exe [ITS ARGUMENTS]]
//     FOLDER   holds the programs of Zdohad, one.sh and the word lists beside it, the folder sky, and answers.lines, see install.ps1
//     With STELLARIUM.exe it starts that program too, unless it already runs, and ends with it. ZDOHAD_PORT 8090 and ZDOHAD_ASK, the file with the word, can be
//     told by the environment. The place of the observer comes from Stellarium and goes to the programs of this folder, nowhere else.
// Words:  sky  what stands in the sky now, what a bare eye sees of it, the day by the almanac of India; and then the sky is watched as a
//              stream of pictures without an end, and all that goes its own way among the stars gets a circle, see film below
//         clear  the watching ends
//         new  what the ZTF survey saw for the first time last night (Fink broker, asked at most once in six hours)
//         photo  the newest photograph of the folder photos: where it belongs on the sphere, what is on it and what should not be
#![windows_subsystem = "windows"]
use std::os::windows::process::CommandExt;
use std::{cell::RefCell, collections::HashMap, env, fs, io::{BufRead, BufReader, Read, Write}, net::{TcpListener, TcpStream}, path::{Path, PathBuf}, process::{Child, ChildStdout, Command, Stdio}, thread::sleep, time::{Duration, Instant, SystemTime}};

// While the sky is watched nothing may stand in the picture but the sky; afterwards every switch is put back as it was.
const SWITCHES: [(&str, &str); 25] = [
    ("StelCore.currentProjectionTypeKey", "ProjectionPerspective"), ("StelMovementMgr.equatorialMount", "true"), ("StelGui.visible", "false"),
    ("LandscapeMgr.landscapeDisplayed", "false"), ("LandscapeMgr.fogDisplayed", "false"), ("LandscapeMgr.atmosphereDisplayed", "false"),
    ("LandscapeMgr.cardinalPointsDisplayed", "false"), ("LandscapeMgr.ordinalPointsDisplayed", "false"), ("LandscapeMgr.labelsDisplayed", "false"),
    ("GridLinesMgr.gridlinesDisplayed", "false"), ("StarMgr.flagLabelsDisplayed", "false"), ("SolarSystem.labelsDisplayed", "false"),
    ("SolarSystem.flagHints", "false"), ("SolarSystem.flagMarkers", "false"), ("SolarSystem.trailsDisplayed", "false"), ("SolarSystem.flagOrbits", "false"),
    ("NebulaMgr.flagHintDisplayed", "false"), ("ConstellationMgr.linesDisplayed", "false"), ("ConstellationMgr.namesDisplayed", "false"),
    ("ConstellationMgr.artDisplayed", "false"), ("ConstellationMgr.boundariesDisplayed", "false"), ("Satellites.flagHintsVisible", "true"), ("Satellites.flagHideInvisible", "true"),
    ("Satellites.flagLabelsVisible", "false"), ("Satellites.flagOrbitLines", "false"),
];
// The words of the watching: so many lines, so wide, on the right.
const ROWS: usize = 30;
const COLUMN: usize = 310;
const SECOND: f64 = 1.0 / 86400.0;

// How the flat picture of 1152 x 768 points lies on the sphere: the length of the lens and the middle in tenths of a point, the rest in degrees.
#[derive(Clone, Copy)]
struct View { f: f64, ra: f64, dec: f64, roll: f64, mx: f64, my: f64, words: Option<(f64, f64)> }
impl View {
    // From a point of the picture, in tenths, to the sphere: the way back of the flat projection.
    fn place(&self, x: f64, y: f64) -> (f64, f64) {
        let (r, u, t) = ((x - self.mx) / self.f, (self.my - y) / self.f, self.roll.to_radians());
        let (east, north) = (u * t.sin() - r * t.cos(), u * t.cos() + r * t.sin());
        let d = self.dec.to_radians();
        let down = d.cos() - north * d.sin();
        ((self.ra + east.atan2(down).to_degrees()).rem_euclid(360.0), ((d.sin() + north * d.cos()) / (east * east + down * down).sqrt()).atan().to_degrees())
    }
}

fn apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (d, e) = (a.1.to_radians(), b.1.to_radians());
    (d.sin() * e.sin() + d.cos() * e.cos() * (a.0 - b.0).to_radians().cos()).clamp(-1.0, 1.0).acos().to_degrees()
}

// A picture of the window, a BMP of 24 or 32 bits, as 1152 x 768 bytes of grey: the widest piece 3 : 2 from its left side, each point the mean
// of what it covers. Where the words stand, from the point `words` of the window on in the upper `low` ones, the sky beside them is laid as in a mirror: letters are no stars, and an edge would look like one.
// Gives also the size of the window and how high that piece is in it.
fn grey(bmp: &[u8], words: usize, low: usize) -> Option<(Vec<u8>, usize, usize, usize)> {
    let long = |i: usize| bmp.get(i..i + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let (from, w, h, deep) = (long(10)? as usize, long(18)? as usize, long(22)?, *bmp.get(28)? as usize / 8);
    let (up, h) = (h > 0, h.unsigned_abs() as usize);
    let row = (w * deep + 3) / 4 * 4;
    if deep < 3 || w < 100 || h < 100 || bmp.len() < from + row * h { return None; }
    let (cw, ch) = if w * 2 > h * 3 { (h * 3 / 2, h) } else { (w, w * 2 / 3) };
    let (left, top) = (0, (h - ch) / 2);
    let mut out = Vec::with_capacity(884736);
    for y in 0..768 {
        let (y0, y1) = (top + y * ch / 768, top + ((y + 1) * ch).div_ceil(768));
        for x in 0..1152 {
            let (x0, x1) = (left + x * cw / 1152, left + ((x + 1) * cw).div_ceil(1152));
            let (mut sum, mut n) = (0u32, 0u32);
            for v in y0..y1 {
                let line = from + if up { h - 1 - v } else { v } * row;
                for u in x0..x1 { let p = &bmp[line + u * deep..]; sum += p[0] as u32 * 29 + p[1] as u32 * 150 + p[2] as u32 * 77; n += 256; }
            }
            out.push((sum / n) as u8);
        }
    }
    let edge = (words * 1152).div_ceil(cw);
    if edge > 0 && edge < 1152 { for y in 0..768 { if top + y * ch / 768 < low { for x in edge..1152 { out[y * 1152 + x] = out[y * 1152 + (2 * edge - 1).saturating_sub(x)]; } } } }
    Some((out, w, h, ch))
}

type Try<T> = Result<T, String>;

// The parts are programs for a terminal; none of them may open a black window over the sky.
fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command { let mut c = Command::new(program); c.creation_flags(0x0800_0000); c }

struct Bridge { home: PathBuf, port: u16, ask: PathBuf, words: HashMap<String, String>, laws: RefCell<HashMap<&'static str, Law>> }

fn ask_http(port: u16, method: &str, path: &str, body: &str) -> Try<String> {
    let mut s = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(2)).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(20))).ok();
    write!(s, "{method} {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).map_err(|e| e.to_string())?;
    let mut all = Vec::new();
    s.read_to_end(&mut all).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&all).into_owned();
    let (head, rest) = text.split_once("\r\n\r\n").ok_or("no answer")?;
    if !head.contains(" 200 ") { return Err(format!("{} {}", head.lines().next().unwrap_or(""), rest)); }
    Ok(rest.to_string())
}

fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"()-_.,\"".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

// A text for a script of Stellarium, safe between quotes whatever is in it.
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() { match c { '"' | '\\' => { out.push('\\'); out.push(c) } c if (c as u32) < 32 => out.push(' '), c => out.push(c) } }
    out + "\""
}

// The number after "name": in the answer of the plugin.
fn field(json: &str, name: &str) -> Try<f64> {
    let at = json.find(&format!("\"{name}\"")).ok_or(format!("no {name}"))? + name.len() + 2;
    let t: String = json[at..].chars().skip_while(|c| *c == ':' || c.is_whitespace()).take_while(|c| "+-.eE0123456789".contains(*c)).collect();
    t.parse().map_err(|_| format!("no number {name}"))
}

// The number or word after `name` in a line of Zdohad.
fn after<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let mut w = line.split_whitespace();
    while let Some(x) = w.next() { if x == name { return w.next(); } }
    None
}
fn number(line: &str, name: &str) -> f64 { after(line, name).and_then(|v| v.parse().ok()).unwrap_or(0.0) }

// A long sentence goes on in the next line.
fn rows(lines: &[String], long: usize) -> Vec<String> {
    let mut rows: Vec<String> = vec![];
    for l in lines {
        let mut row = String::new();
        for w in l.split(' ') {
            if !row.is_empty() && row.chars().count() + w.chars().count() >= long { rows.push(row); row = String::from("  "); }
            if !row.is_empty() { row.push(' '); }
            row += w;
        }
        rows.push(row);
    }
    rows
}

fn degrees(v: f64) -> String { quote(&format!("{v:.6}")) }

impl Bridge {
    fn word<'a>(&'a self, k: &'a str) -> &'a str { self.words.get(k).map(|s| s.as_str()).unwrap_or(k) }

    fn program(&self, name: &str, arguments: &[String], input: &str) -> Try<String> {
        let mut c = quiet(self.home.join(format!("{name}.exe"))).args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("{name}: {e}"))?;
        let mut pipe = c.stdin.take().unwrap();
        let text = input.to_string();
        let feed = std::thread::spawn(move || { pipe.write_all(text.as_bytes()).ok(); });
        let out = c.wait_with_output().map_err(|e| e.to_string())?;
        feed.join().ok();
        if !out.status.success() { return Err(format!("{name} stopped")); }
        Ok(String::from_utf8_lossy(&out.stdout).replace('\r', ""))
    }

    fn draw(&self, script: &str) -> Try<()> {
        // The script that asked may still be ending.
        for _ in 0..40 {
            if ask_http(self.port, "GET", "/api/scripts/status", "")?.replace(' ', "").contains("\"scriptIsRunning\":false") { break; }
            sleep(Duration::from_millis(100));
        }
        ask_http(self.port, "POST", "/api/scripts/direct", &format!("code={}", encode(script))).map(|_| ())
    }

    // The plugin takes no more than 16000 bytes at once; a longer script goes in pieces, each of whole lines.
    fn draw_long(&self, script: &str) -> Try<()> {
        let mut piece = String::new();
        for l in script.lines() {
            if !piece.is_empty() && encode(&piece).len() + encode(l).len() > 12000 { self.draw(&piece)?; piece.clear(); }
            piece += l;
            piece.push('\n');
        }
        self.draw(&piece)
    }

    // The sentences on the right, one under another, for on the left Stellarium itself tells of the chosen body; the first is the title.
    fn panel(&self, lines: &[String]) -> String {
        let mut s = String::from("LabelMgr.deleteAllLabels(); MarkerMgr.deleteAllMarkers();\nvar x = Math.max(20, core.getScreenWidth() - 620);\n");
        for (i, l) in rows(lines, 62).iter().take(30).enumerate() {
            let (size, colour) = if i == 0 { (20, "#ffd27f") } else { (16, "#dfe8ff") };
            s += &format!("LabelMgr.labelScreen({}, x, {}, true, {size}, \"{colour}\");\n", quote(l), if i == 0 { 90 } else { 98 + i * 26 });
        }
        s
    }

    fn circle(&self, ra: f64, dec: f64, colour: &str, size: u32, name: &str) -> String {
        format!("MarkerMgr.markerEquatorial({}, {}, true, true, \"circle\", \"{colour}\", {size});\nLabelMgr.labelEquatorial({}, {}, {}, true, 15, \"{colour}\", \"E\", 14);\n",
            degrees(ra), degrees(dec), quote(name), degrees(ra), degrees(dec))
    }

    fn state(&self) -> Try<String> { ask_http(self.port, "GET", "/api/main/status", "") }

    // Where the window looks: a direction of 2000 and the width of the field.
    fn looks(&self) -> Try<((f64, f64), f64)> {
        let v = ask_http(self.port, "GET", "/api/main/view", "")?;
        let at = v.find("\"j2000\":\"[").ok_or("no j2000")? + 10;
        let n: Vec<f64> = v[at..].split(']').next().unwrap_or("").split(',').filter_map(|t| t.trim().parse().ok()).collect();
        if n.len() != 3 { return Err("no direction".into()); }
        Ok(((n[1].atan2(n[0]).to_degrees().rem_euclid(360.0), n[2].atan2(n[0].hypot(n[1])).to_degrees()), field(&self.state()?, "fov")?))
    }

    // The switches of Stellarium as they are, or None for one that this Stellarium has not got.
    fn switches(&self) -> Try<Vec<(&'static str, String)>> {
        let all = ask_http(self.port, "GET", "/api/stelproperty/list", "")?;
        Ok(SWITCHES.iter().filter_map(|(name, _)| {
            let rest = &all[all.find(&format!("\"{name}\":"))?..];
            let rest = &rest[rest.find("\"value\":")? + 8..];
            Some((*name, rest.split([',', '}']).next()?.trim().trim_matches('"').to_string()))
        }).collect())
    }
    fn switch(&self, name: &str, value: &str) { ask_http(self.port, "POST", "/api/stelproperty/set", &format!("id={}&value={}", encode(name), encode(value))).ok(); }

    // Watches the sky until the next word. The time of Stellarium goes on by five seconds from picture to picture; the keys that make time run
    // quicker in Stellarium make this step longer as many times, so that by days the planets go and by seconds the satellites.
    fn film(&self, head: &[String], marks: &str) -> Try<()> {
        let before = self.state()?;
        let (jd, mut rate, wide) = (field(&before, "jday")?, field(&before, "timerate")?, field(&before, "fov")?);
        let kept = self.switches()?;
        for (name, value) in SWITCHES { if kept.iter().any(|k| k.0 == name && k.1 != value) { self.switch(name, value); } }
        if rate == 0.0 { rate = SECOND; }
        self.draw(&format!("core.setTimeRate({}); {}", rate / SECOND, if !(5.0..=75.0).contains(&wide) { "StelMovementMgr.zoomTo(60, 0.5);" } else { "" }))?;
        sleep(Duration::from_millis(900));
        let (looked, begun, flow) = (self.looks()?, Instant::now(), field(&before, "timerate")?);
        let told = self.watch(head, marks, jd, &kept);
        for (name, value) in &kept { self.switch(name, value); }
        let zoom = if (5.0..=75.0).contains(&wide) { String::new() } else { format!("StelMovementMgr.zoomTo({wide}, 0.5);") };
        // The time and the place looked at come back too.
        self.draw(&format!("LabelMgr.deleteAllLabels(); MarkerMgr.deleteAllMarkers(); core.setTimeRate({}); core.setJDay({:.8}); core.moveToRaDecJ2000({}, {}, 0); {zoom}",
            flow / SECOND, jd + begun.elapsed().as_secs_f64() * flow, degrees(looked.0.0), degrees(looked.0.1))).ok();
        told
    }

    fn watch(&self, head: &[String], marks: &str, start: f64, kept: &[(&'static str, String)]) -> Try<()> {
        let work = self.home.join("work");
        fs::create_dir_all(&work).map_err(|e| e.to_string())?;
        let (mut jd, mut step) = (start, 0.0);
        let mut eye: Option<Eye> = None;
        let (mut looked, mut bodies_at) = (((0.0, 0.0), 0.0), Instant::now() - Duration::from_secs(9));
        let mut names: HashMap<i64, String> = HashMap::new();
        let mut starts: HashMap<i64, ((f64, f64), f64)> = HashMap::new();
        let mut lights: Vec<String> = vec![];
        // A label comes into sight slowly, so the lines stay and only their text changes. Stellarium numbers its labels in a row.
        let mut shown = vec![String::from(" "); ROWS];
        let mut s = format!("LabelMgr.deleteAllLabels(); MarkerMgr.deleteAllMarkers(); var x = Math.max(20, core.getScreenWidth() - {});\n", COLUMN - 6);
        for i in 0..ROWS { s += &format!("{}LabelMgr.labelScreen(\" \", x, {}, true, {}, \"{}\");\n", if i == 0 { "var first = " } else { "" }, 60 + i * 24, if i == 0 { 18 } else { 14 }, if i == 0 { "#ffd27f" } else { "#dfe8ff" }); }
        s += "core.resetOutput(); core.output(first); core.saveOutputAs(\"zdohad-first.txt\");\n";
        let told = self.ask.parent().unwrap_or(Path::new(".")).join("zdohad-first.txt");
        fs::remove_file(&told).ok();
        self.draw_long(&s)?;
        let mut first = None;
        for _ in 0..50 {
            first = fs::read_to_string(&told).ok().and_then(|t| t.trim().parse::<usize>().ok());
            if first.is_some() { break; }
            sleep(Duration::from_millis(100));
        }
        fs::remove_file(&told).ok();
        let first = first.ok_or("no labels")?;
        let (mut next, mut named) = (first + ROWS, 0);
        let mut view = View { f: 1.0, ra: 0.0, dec: 0.0, roll: 0.0, mx: 5760.0, my: 3840.0, words: None };
        for shot in 0u64.. {
            let begun = Instant::now();
            if fs::metadata(&self.ask).map(|m| m.len() > 0).unwrap_or(false) { return Ok(()); }
            let now = self.state()?;
            let (clock, rate) = (field(&now, "jday")?, field(&now, "timerate")?);
            // Somebody has stopped the time: the watching waits.
            if rate == 0.0 { sleep(Duration::from_millis(300)); jd = clock; continue; }
            let longer = 5.0 * rate;
            let look = self.looks()?;
            let moved = apart(look.0, looked.0) > look.1 / 1500.0 || (look.1 - looked.1).abs() > look.1 / 1000.0;
            let jumped = (clock - jd).abs() > rate.abs() * 5.0 + longer.abs() * 3.0 + 60.0 * SECOND;
            if jumped { jd = clock; }
            // Another place, another time, another step: the following begins anew.
            if moved || jumped || (longer - step).abs() > longer.abs() / 100.0 {
                eye = Some(Eye::open(&self.home)?);
                names.clear();
                starts.clear();
                // From day to day a satellite is each time somewhere else, and nobody can follow it.
                if kept.iter().any(|k| k.0 == "Satellites.flagHintsVisible") { self.switch("Satellites.flagHintsVisible", if longer.abs() < 65.0 * SECOND { "true" } else { "false" }); }
                lights.clear();
                step = longer;
            }
            looked = look;
            jd += step;
            // The circles stand where the lights must be in this picture, but they are drawn after it was taken.
            let mut lines = head.to_vec();
            lines.push(String::new());
            lines.push(format!("{} {}", self.word("moves"), self.pace(step)));
            let (mut rings, mut some) = (String::new(), 0);
            for l in &lights {
                let (x, y) = (number(l, "x10") + number(l, "vx10"), number(l, "y10") + number(l, "vy10"));
                let id = number(l, "way") as i64;
                let p = view.place(x, y);
                // The words hide what is under them.
                if view.words.is_some_and(|w| x >= w.0 && y < w.1) || some >= 24 { continue; }
                let from = *starts.entry(id).or_insert((p, jd));
                let mut speed = number(l, "vx10").hypot(number(l, "vy10")) / view.f * 57.29578 / (step.abs() / SECOND);
                if (jd - from.1).abs() > step.abs() * 2.5 { speed = apart(p, from.0) / ((jd - from.1).abs() / SECOND); }
                let known = names.get(&id).map(|n| self.word(n).to_string());
                let name = known.clone().unwrap_or_else(|| format!("{} {id}", self.word(if speed > 0.01 { "quick" } else { "unknown" })));
                rings += &self.circle(p.0, p.1, if known.is_some() { "#7fff9f" } else if speed > 0.01 { "#7fdfff" } else { "#ff5f5f" }, 22, &name);
                some += 1;
                if some <= 14 { lines.push(format!("{name}: {}", if speed > 0.01 { format!("{speed:.2}° {}", self.word("asecond")) } else if speed > 0.0003 { format!("{:.0}° {}", speed * 3600.0, self.word("anhour")) } else { format!("{:.2}° {}", speed * 86400.0, self.word("aday")) })); }
            }
            if some == 0 { lines.push(self.word("still").to_string()); }
            let name = format!("zdohad-{shot}");
            let file = work.join(format!("{name}.bmp"));
            let mut now_rows = rows(&lines, 36);
            now_rows.resize(ROWS, String::from(" "));
            let mut words = String::new();
            for (i, t) in now_rows.iter().enumerate() { if *t != shown[i] { words += &format!("LabelMgr.setLabelText({}, {});\n", first + i, quote(if t.is_empty() { " " } else { t })); } }
            shown = now_rows;
            let gone: String = (next - named..next).map(|i| format!("LabelMgr.deleteLabel({i});")).collect();
            let near = if some == 0 && (jd - start).abs() < 0.02 { marks } else { "" };
            self.draw_long(&format!("{gone} MarkerMgr.deleteAllMarkers(); core.setJDay({jd:.8}); core.wait(0.03);\ncore.screenshot({}, false, {}, true);\n{words}{rings}{near}",
                quote(&name), quote(&work.to_string_lossy().replace('\\', "/"))))?;
            named = rings.matches("labelEquatorial").count() + near.matches("labelEquatorial").count();
            next += named;
            let mut got = None;
            for _ in 0..100 {
                if let Some(g) = fs::read(&file).ok().and_then(|b| { let w = u32::from_le_bytes([*b.get(18)?, *b.get(19)?, *b.get(20)?, *b.get(21)?]) as usize; grey(&b, w.saturating_sub(COLUMN), 60 + ROWS * 24) }) { got = Some(g); break; }
                sleep(Duration::from_millis(20));
            }
            fs::remove_file(&file).ok();
            let (picture, w, h, high) = got.ok_or("no picture of the window")?;
            // The field is told along the shorter side of the window. North of today is not quite north of 2000: the pole went to the side of
            // right ascension 0 by 20 seconds of arc a year, and the top of the picture looks at the pole of today.
            let went = (jd - 2451545.0) / 365.25 * 20.04 / 3600.0;
            let (ra, dec) = look.0;
            let tenths = 7680.0 / high as f64;
            view = View { f: w.min(h) as f64 / 2.0 / (look.1 / 2.0).to_radians().tan() * tenths, ra, dec, mx: w as f64 / 2.0 * tenths, my: 3840.0,
                words: Some((w.saturating_sub(COLUMN) as f64 * tenths, ((60 + ROWS * 24) as f64 - (h - high) as f64 / 2.0) * tenths)),
                roll: 0.0 - went * ra.to_radians().sin() / dec.to_radians().cos().max(0.01) };
            lights = eye.as_mut().ok_or("no eye")?.see(picture)?;
            // Who is it? The laws of the sky are asked where every body stands at this moment.
            if lights.iter().any(|l| !names.contains_key(&(number(l, "way") as i64))) && bodies_at.elapsed() > Duration::from_secs(2) {
                bodies_at = Instant::now();
                let bodies = self.bodies(&now, jd)?;
                for l in &lights {
                    let p = view.place(number(l, "x10"), number(l, "y10"));
                    let near = bodies.lines().filter(|b| b.starts_with("sight body")).map(|b| (apart(p, (number(b, "ra") / 1e6, number(b, "dec") / 1e6)), b)).min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((far, b)) = near { if far < 0.4 { names.insert(number(l, "way") as i64, after(b, "name").unwrap_or("").to_string()); } }
                }
            }
            if let Some(rest) = Duration::from_millis(400).checked_sub(begun.elapsed()) { sleep(rest); }
        }
        Ok(())
    }

    // How much time lies between two pictures, in words.
    fn pace(&self, step: f64) -> String {
        let s = (step / SECOND).abs();
        let (n, w) = if s < 100.0 { (s, "seconds") } else if s < 6000.0 { (s / 60.0, "minutes") } else if s < 100000.0 { (s / 3600.0, "hours") } else { (s / 86400.0, "days") };
        format!("{n:.0} {}", self.word(w))
    }

    fn bodies(&self, now: &str, jd: f64) -> Try<String> {
        if !now.contains("\"planet\":\"Earth\"") { return Err(self.word("notearth").into()); }
        self.law("here", &format!("stand lat {:.0} lon {:.0} high {:.0}\n", field(now, "latitude")? * 1e6, field(now, "longitude")? * 1e6, field(now, "altitude")?), jd)
    }

    // Where the bodies stand at a time. The first answer takes many seconds, for the way there begins in 2000; so the program stays and waits.
    fn law(&self, which: &'static str, stand: &str, jd: f64) -> Try<String> {
        if jd < 2415021.5 { return Err(self.word("early").into()); }
        let mut laws = self.laws.borrow_mut();
        if !laws.contains_key(which) { laws.insert(which, Law::open(&self.home)?); }
        let l = laws.get_mut(which).ok_or("wander")?;
        // Of all that was asked only the last answer is of use.
        let told = l.ask(stand, jd).and_then(|()| { let mut t = String::new(); while l.waits > 0 { t = l.hear()?; } Ok(t) });
        if told.is_err() { laws.remove(which); }
        told
    }
    // Begins the long way before anybody asks.
    fn warm(&self) {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) * SECOND + 2440587.5;
        for which in ["here", "middle"] { if let Ok(mut l) = Law::open(&self.home) { if l.ask("", now).is_ok() { self.laws.borrow_mut().insert(which, l); } } }
    }

    fn sky(&self) -> Try<(Vec<String>, String)> {
        let now = self.state()?;
        let (lat, lon) = (field(&now, "latitude")?, field(&now, "longitude")?);
        let place = [format!("{:.0}", lat * 1e6), format!("{:.0}", lon * 1e6)];
        let seen = self.bodies(&now, field(&now, "jday")?)?;
        let shells = self.program("shells", &[], &seen)?;
        let middle = self.law("middle", "", field(&now, "jday")?)?;
        let almanac = self.program("almanac", &["23857".into(), place[0].clone(), place[1].clone()], &middle)?;
        let mut lines = vec![self.word("sky").to_string()];
        let (mut yes, mut no, mut marks) = (vec![], vec![], String::new());
        for l in shells.lines().filter(|l| l.starts_with("sight body")) {
            let alt = number(l, "alt") / 1000.0;
            if alt <= 0.0 { continue; }
            let name = self.word(after(l, "name").unwrap_or("")).to_string();
            let eye = after(l, "eye") == Some("1");
            if eye { yes.push(format!("{name} {alt:.0}°")) } else { no.push(format!("{name} {alt:.0}°")) }
            marks += &self.circle(number(l, "ra") / 1e6, number(l, "dec") / 1e6, if eye { "#7fff9f" } else { "#ff9f7f" }, 18, &name);
        }
        let none = self.word("none").to_string();
        let join = |v: Vec<String>| if v.is_empty() { none.clone() } else { v.join(", ") };
        lines.push(format!("{} {}", self.word("eye"), join(yes)));
        lines.push(format!("{} {}", self.word("noeye"), join(no)));
        if let Some(l) = almanac.lines().find(|l| l.starts_with("sight almanac")) {
            let t = number(l, "tithi") as i64;
            let (half, n) = if t > 15 { ("dark", t - 15) } else { ("bright", t) };
            let m = number(l, "mansion") as i64;
            lines.push(format!("{} {}, {}", self.word("tithi"), n, self.word(half)));
            lines.push(format!("{} {}", self.word("month"), self.word(&format!("m{}", number(l, "month") as i64))));
            lines.push(format!("{} {}, {} {}", self.word("mansion"), self.word(&format!("n{m}")), self.word("quarter"), number(l, "quarter") as i64));
            if after(l, "rising").is_some() { lines.push(format!("{} {}", self.word("rising"), self.word(&format!("z{}", (number(l, "rising") / 30000.0) as i64 + 1)))); }
        }
        Ok((lines, marks))
    }

    fn new(&self) -> Try<String> {
        let kept = self.home.join("night.txt");
        let old = fs::metadata(&kept).and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok()).map(|d| d.as_secs()).unwrap_or(u64::MAX);
        if old > 6 * 3600 {
            let got = quiet("curl.exe").args(["-s", "-f", "-m", "60", "https://api.ztf.fink-portal.org/api/v1/latests?class=SN%20candidate&n=200&columns=i:objectId,i:ra,i:dec,i:magpsf,i:ndethist,i:jd&output-format=csv"]).output().map_err(|e| e.to_string())?;
            if !got.status.success() || got.stdout.is_empty() { return Err(self.word("nonet").into()); }
            let told = self.program("watch", &["190".into(), "10".into()], &String::from_utf8_lossy(&got.stdout))?;
            fs::write(&kept, told).map_err(|e| e.to_string())?;
        }
        let text = fs::read_to_string(&kept).map_err(|e| e.to_string())?;
        let mut all: Vec<(f64, String, f64, f64, i64)> = vec![];
        for l in text.lines() {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w.len() < 6 || all.iter().any(|a| a.1 == w[0]) { continue; }
            let n = |i: usize| w[i].parse::<f64>().unwrap_or(0.0);
            all.push((n(3) / 100.0, w[0].into(), n(1) / 1e6, n(2) / 1e6, n(4) as i64));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut lines = vec![self.word("new").to_string(), format!("{} {}", self.word("many"), all.len()), self.word("maybe").to_string()];
        let mut marks = String::new();
        for (i, (light, name, ra, dec, times)) in all.iter().take(15).enumerate() {
            lines.push(format!("{}. {name}: {} {light:.1}, {} {times}", i + 1, self.word("light"), self.word("times")));
            marks += &self.circle(*ra, *dec, "#ff7fdf", 16, &format!("{} {name}", i + 1));
        }
        lines.push(self.word("source").to_string());
        Ok(self.panel(&lines) + &marks)
    }

    fn photo(&self) -> Try<String> {
        let mut found: Vec<(SystemTime, PathBuf)> = fs::read_dir(self.home.join("photos")).map_err(|e| e.to_string())?.flatten().map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()).map(|e| ["jpg", "jpeg", "png", "bmp", "tif", "tiff"].contains(&e.to_lowercase().as_str())).unwrap_or(false))
            .filter_map(|p| Some((fs::metadata(&p).ok()?.modified().ok()?, p))).collect();
        found.sort();
        let Some((_, newest)) = found.pop() else { return Ok(self.panel(&[self.word("photo").to_string(), format!("{} {}", self.word("nophoto"), self.home.join("photos").display())])); };
        let work = self.home.join("work");
        fs::create_dir_all(&work).map_err(|e| e.to_string())?;
        let at = |n: &str| work.join(n);
        let told = quiet("powershell.exe").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(self.home.join("photo.ps1")).arg(&newest).arg(&work).output().map_err(|e| e.to_string())?;
        let told = String::from_utf8_lossy(&told.stdout).trim().to_string();
        let mut w = told.split_whitespace();
        let (Some("ok"), Some(focus)) = (w.next(), w.next()) else { return Err(format!("{} {}", self.word("badphoto"), newest.file_name().unwrap_or_default().to_string_lossy())); };
        let when = w.next().unwrap_or("");
        let sh = ["C:/Program Files/Git/bin/sh.exe", "C:/Program Files (x86)/Git/bin/sh.exe"].iter().find(|p| Path::new(p).exists()).ok_or("Git is not installed")?;
        let slash = |p: PathBuf| p.to_string_lossy().replace('\\', "/");
        let mut c = quiet(sh);
        c.arg(slash(self.home.join("one.sh"))).arg("photo").arg(slash(self.home.clone())).arg(slash(self.home.join("sky"))).arg(slash(at("photo.sky"))).args([focus, "1"]).env("LINES", slash(at("told")));
        if !when.is_empty() { c.arg(when); }
        let out = c.output().map_err(|e| e.to_string())?;
        let mut lines = vec![format!("{} {}", self.word("photo"), newest.file_name().unwrap_or_default().to_string_lossy())];
        lines.extend(String::from_utf8_lossy(&out.stdout).lines().map(|l| l.trim_end().to_string()).filter(|l| !l.is_empty()));
        let text = fs::read_to_string(at("told")).unwrap_or_default();
        let Some(view) = text.lines().find(|l| l.starts_with("view ")) else { return Ok(self.panel(&lines)); };
        let (f, ra, dec, roll) = (number(view, "focus"), number(view, "ra") / 1e6, number(view, "dec") / 1e6, number(view, "roll") / 1e6);
        let (mx, my) = (number(view, "midx"), number(view, "midy"));
        let sheet = View { f, ra, dec, roll, mx, my, words: None };
        let place = |x: f64, y: f64| sheet.place(x, y);
        let mut s = self.panel(&lines);
        // The lower left corner first and then against the clock, whatever the header of StelSkyLayerMgr says: seen by trying.
        let c: Vec<String> = [(0.0, 7680.0), (11520.0, 7680.0), (11520.0, 0.0), (0.0, 0.0)].iter().map(|&(x, y)| { let p = place(x, y); format!("{:.6}, {:.6}", p.0, p.1) }).collect();
        // Stellarium looks for pictures of scripts only beside the scripts, and keeps one it has seen under its name.
        let shelf = self.ask.parent().unwrap_or(Path::new(".")).join("scripts");
        for e in fs::read_dir(&shelf).map_err(|e| e.to_string())?.flatten() { if e.file_name().to_string_lossy().starts_with("zdohad-photo-") { fs::remove_file(e.path()).ok(); } }
        let name = format!("zdohad-photo-{}.png", SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
        fs::copy(at("photo.png"), shelf.join(&name)).map_err(|e| e.to_string())?;
        s += &format!("core.removeSkyImage(\"zdohad\"); core.loadSkyImage(\"zdohad\", {}, {}, 2.5, 11, true);\n", quote(&name), c.join(", "));
        for l in text.lines().filter(|l| l.starts_with("sight flash") && after(l, "cause").is_none()).take(20) { s += &self.circle(number(l, "ra") / 1e6, number(l, "dec") / 1e6, "#ff5f5f", 18, self.word("unknown")); }
        // The sky of that hour, and no ground before it: the photograph may show what is now below the horizon.
        if !when.is_empty() { s += &format!("core.setTimeRate(0); core.setDate({}, \"utc\");\n", quote(&format!("{when}:00"))); }
        s += "LandscapeMgr.setFlagLandscape(false); LandscapeMgr.setFlagFog(false); LandscapeMgr.setFlagAtmosphere(false);\n";
        let p = place(mx, my);
        s += &format!("core.moveToRaDecJ2000({}, {}, 1.5); StelMovementMgr.zoomTo(30, 1.5);\n", degrees(p.0), degrees(p.1));
        Ok(s)
    }

    fn answer(&self, word: &str) {
        if word == "clear" { return; }
        if word == "sky" {
            let shown = self.sky().and_then(|(lines, marks)| { self.draw_long(&(self.panel(&lines) + &marks))?; Ok((lines, marks)) });
            match shown.and_then(|(lines, marks)| { sleep(Duration::from_secs(3)); self.film(&lines, &marks) }) {
                Ok(()) => {}
                Err(e) => { self.draw(&self.panel(&[self.word("trouble").to_string(), e])).ok(); }
            }
            return;
        }
        let told = match word { "new" => self.new(), "photo" => self.photo(), _ => return };
        let script = told.unwrap_or_else(|e| self.panel(&[self.word("trouble").to_string(), e]));
        if let Err(e) = self.draw_long(&script) { eprintln!("{word}: {e}"); }
    }
}

// wander.exe at work, which has gone to some time already: from there on it is near to any other.
struct Law { child: Child, out: BufReader<ChildStdout>, waits: usize }
impl Law {
    fn open(home: &Path) -> Try<Law> {
        let mut child = quiet(home.join("wander.exe")).arg("places").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("wander: {e}"))?;
        let out = BufReader::new(child.stdout.take().ok_or("wander")?);
        Ok(Law { child, out, waits: 0 })
    }
    fn ask(&mut self, stand: &str, jd: f64) -> Try<()> {
        // A line it does not know comes back as it was and tells where the answer ends.
        self.child.stdin.as_mut().ok_or("wander")?.write_all(format!("{stand}sight time day {:.0}\nsight told\n", (jd - 2415020.5) * 100000.0).as_bytes()).map_err(|e| format!("wander: {e}"))?;
        self.waits += 1;
        Ok(())
    }
    fn hear(&mut self) -> Try<String> {
        let mut all = String::new();
        loop {
            let mut l = String::new();
            if self.out.read_line(&mut l).map_err(|e| e.to_string())? == 0 { return Err("wander stopped".into()); }
            if l.starts_with("sight told") { self.waits -= 1; return Ok(all); }
            all += &l.replace('\r', "");
        }
    }
}
impl Drop for Law { fn drop(&mut self) { self.child.kill().ok(); self.child.wait().ok(); } }

// drift.exe at work: a picture goes in, and out come the lines of all lights that go their own way.
struct Eye { child: Child, out: BufReader<ChildStdout> }
impl Eye {
    fn open(home: &Path) -> Try<Eye> {
        let mut child = quiet(home.join("drift.exe")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("drift: {e}"))?;
        let out = BufReader::new(child.stdout.take().ok_or("drift")?);
        Ok(Eye { child, out })
    }
    fn see(&mut self, picture: Vec<u8>) -> Try<Vec<String>> {
        self.child.stdin.as_mut().ok_or("drift")?.write_all(&picture).map_err(|e| format!("drift: {e}"))?;
        let mut lights = vec![];
        loop {
            let mut l = String::new();
            if self.out.read_line(&mut l).map_err(|e| e.to_string())? == 0 { return Err("drift stopped".into()); }
            if l.starts_with("sight told") { return Ok(lights); }
            if l.starts_with("sight moves") { lights.push(l.trim_end().to_string()); }
        }
    }
}
impl Drop for Eye { fn drop(&mut self) { self.child.kill().ok(); self.child.wait().ok(); } }

fn main() {
    let a: Vec<String> = env::args().collect();
    let home = PathBuf::from(a.get(1).expect("the folder of Zdohad"));
    let ask = env::var("ZDOHAD_ASK").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(env::var("APPDATA").unwrap_or_default()).join("Stellarium/zdohad-ask.txt"));
    let words = fs::read_to_string(home.join("answers.lines")).expect("answers.lines").lines().filter_map(|l| l.split_once(' ')).map(|(k, v)| (k.to_string(), v.trim().to_string())).collect();
    let b = Bridge { home, port: env::var("ZDOHAD_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8090), ask, words, laws: RefCell::new(HashMap::new()) };
    fs::remove_file(&b.ask).ok();
    // One bridge is enough: the second finds this door taken.
    let Ok(_door) = TcpListener::bind(("127.0.0.1", b.port + 7)) else { return; };
    b.warm();
    // A Stellarium that already runs is taken as it is.
    let runs = ask_http(b.port, "GET", "/api/scripts/status", "").is_ok();
    let (mut turns, mut silent) = (0, 0);
    let mut child = a.get(2).filter(|_| !runs).map(|p| Command::new(p).args(&a[3..]).current_dir(Path::new(p).parent().unwrap_or(Path::new("."))).stdout(Stdio::null()).stderr(Stdio::null()).spawn().expect("Stellarium"));
    loop {
        if let Some(c) = &mut child { if let Ok(Some(_)) = c.try_wait() { return; } }
        // Without a program of its own it ends when Stellarium has been silent for half a minute.
        turns += 1;
        if child.is_none() && turns % 40 == 0 {
            if ask_http(b.port, "GET", "/api/scripts/status", "").is_ok() { silent = 0 } else { silent += 1 }
            if silent > 2 { return; }
        }
        if let Ok(word) = fs::read_to_string(&b.ask) {
            if !word.trim().is_empty() && fs::remove_file(&b.ask).is_ok() { b.answer(word.trim()); }
        }
        sleep(Duration::from_millis(250));
    }
}
