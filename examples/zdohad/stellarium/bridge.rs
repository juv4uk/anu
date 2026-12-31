// Zdohad inside Stellarium. A script of Stellarium, started by a key, leaves a word in a file; this program finds it, asks the parts of
// Zdohad and draws their answer on the sky through the Remote Control plugin of Stellarium, http on this computer only. It is written
// in Rust because a program in Anu can neither open files nor speak to another program.
//
//   rustc -O bridge.rs -o bridge.exe ;   bridge.exe FOLDER [STELLARIUM.exe [ITS ARGUMENTS]]
//     FOLDER   holds the programs of Zdohad, one.sh and the word lists beside it, the folder sky, and answers.lines, see install.ps1
//     With STELLARIUM.exe it starts that program too, unless it already runs, and ends with it. ZDOHAD_PORT 8090 and ZDOHAD_ASK, the file with the word, can be
//     told by the environment. The place of the observer comes from Stellarium and goes to the programs of this folder, nowhere else.
// Words:  sky  what stands in the sky now, what a bare eye sees of it, and the day by the almanac of India
//         new  what the ZTF survey saw for the first time last night (Fink broker, asked at most once in six hours)
//         photo  the newest photograph of the folder photos: where it belongs on the sphere, what is on it and what should not be
#![windows_subsystem = "windows"]
use std::os::windows::process::CommandExt;
use std::{collections::HashMap, env, fs, io::{Read, Write}, net::{TcpListener, TcpStream}, path::{Path, PathBuf}, process::{Command, Stdio}, thread::sleep, time::{Duration, SystemTime}};

type Try<T> = Result<T, String>;

// The parts are programs for a terminal; none of them may open a black window over the sky.
fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command { let mut c = Command::new(program); c.creation_flags(0x0800_0000); c }

struct Bridge { home: PathBuf, port: u16, ask: PathBuf, words: HashMap<String, String> }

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
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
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

    // The sentences on the right, one under another, for on the left Stellarium itself tells of the chosen body; the first is the title.
    fn panel(&self, lines: &[String]) -> String {
        let mut s = String::from("LabelMgr.deleteAllLabels(); MarkerMgr.deleteAllMarkers();\nvar x = Math.max(20, core.getScreenWidth() - 620);\n");
        // A long sentence goes on in the next line.
        let mut rows: Vec<String> = vec![];
        for l in lines {
            let mut row = String::new();
            for w in l.split(' ') {
                if row.chars().count() + w.chars().count() > 62 { rows.push(row); row = String::from("   "); }
                if !row.is_empty() { row.push(' '); }
                row += w;
            }
            rows.push(row);
        }
        for (i, l) in rows.iter().take(30).enumerate() {
            let (size, colour) = if i == 0 { (20, "#ffd27f") } else { (16, "#dfe8ff") };
            s += &format!("LabelMgr.labelScreen({}, x, {}, true, {size}, \"{colour}\");\n", quote(l), if i == 0 { 90 } else { 98 + i * 26 });
        }
        s
    }

    fn circle(&self, ra: f64, dec: f64, colour: &str, size: u32, name: &str) -> String {
        format!("MarkerMgr.markerEquatorial({}, {}, true, true, \"circle\", \"{colour}\", {size});\nLabelMgr.labelEquatorial({}, {}, {}, true, 15, \"{colour}\", \"E\", 14);\n",
            degrees(ra), degrees(dec), quote(name), degrees(ra), degrees(dec))
    }

    fn sky(&self) -> Try<String> {
        let now = ask_http(self.port, "GET", "/api/main/status", "")?;
        let (lat, lon, high) = (field(&now, "latitude")?, field(&now, "longitude")?, field(&now, "altitude")?);
        if !now.contains("\"planet\":\"Earth\"") { return Err(self.word("notearth").into()); }
        let day = ((field(&now, "jday")? - 2415020.5) * 100000.0).round();
        let moment = format!("sight time day {day:.0}\n");
        let place = [format!("{:.0}", lat * 1e6), format!("{:.0}", lon * 1e6)];
        let seen = self.program("wander", &["places".into()], &format!("stand lat {} lon {} high {high:.0}\n{moment}", place[0], place[1]))?;
        let shells = self.program("shells", &[], &seen)?;
        let middle = self.program("wander", &["places".into()], &moment)?;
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
        Ok(self.panel(&lines) + &marks)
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
        // From a point of the photograph, in tenths, to the sphere: the way back of the flat projection.
        let place = |x: f64, y: f64| {
            let (r, u, t) = ((x - mx) / f, (my - y) / f, roll.to_radians());
            let (east, north) = (u * t.sin() - r * t.cos(), u * t.cos() + r * t.sin());
            let d = dec.to_radians();
            let down = d.cos() - north * d.sin();
            ((ra + east.atan2(down).to_degrees()).rem_euclid(360.0), ((d.sin() + north * d.cos()) / (east * east + down * down).sqrt()).atan().to_degrees())
        };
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
        let told = match word { "sky" => self.sky(), "new" => self.new(), "photo" => self.photo(), _ => return };
        let script = told.unwrap_or_else(|e| self.panel(&[self.word("trouble").to_string(), e]));
        if let Err(e) = self.draw(&script) { eprintln!("{word}: {e}"); }
    }
}

fn main() {
    let a: Vec<String> = env::args().collect();
    let home = PathBuf::from(a.get(1).expect("the folder of Zdohad"));
    let ask = env::var("ZDOHAD_ASK").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(env::var("APPDATA").unwrap_or_default()).join("Stellarium/zdohad-ask.txt"));
    let words = fs::read_to_string(home.join("answers.lines")).expect("answers.lines").lines().filter_map(|l| l.split_once(' ')).map(|(k, v)| (k.to_string(), v.trim().to_string())).collect();
    let b = Bridge { home, port: env::var("ZDOHAD_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8090), ask, words };
    fs::remove_file(&b.ask).ok();
    // One bridge is enough: the second finds this door taken.
    let Ok(_door) = TcpListener::bind(("127.0.0.1", b.port + 7)) else { return; };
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
