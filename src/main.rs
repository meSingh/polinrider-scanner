//! The `polinrider` binary.
//!
//! Argument handling lives in `cli`, which refuses anything it does not
//! recognise before a single file is read. This binary moves things; a typo
//! must not get as far as doing work.

use polinrider::awake::Awake;
use polinrider::checks::{OnInfectedConfig, Sink};
use polinrider::cli::{self, Command, Rejection};
use polinrider::guide::{self, Console, Session};
use polinrider::host::{Host, LiveHost, Snapshot};
use polinrider::indicators::Indicators;
use polinrider::progress;
use polinrider::quarantine::{Apply, DryRun, Quarantine};
use polinrider::remote::{self, Forge, GitHub, Supplied};
use polinrider::report::Report;
use polinrider::scan::{self, Event, Run, Scope, Target};
use polinrider::screen::{Frame, Screen};
use polinrider::ui::{Span, Ui};
use polinrider::verdict::ExitCode;

use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode as ProcExit;

/// Print to standard output, and carry on if nobody is reading.
///
/// `println!` panics when the reader has gone away, and `polinrider | head`
/// is an ordinary thing to type. A scan that has finished has an exit code to
/// return whether or not anybody read its report to the end, and a crash with
/// a Rust backtrace hint is not what a security tool should say on its way
/// out. `print_stdout` is denied in Cargo.toml so that this stays the only
/// way anything is printed.
fn emit(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

fn main() -> ProcExit {
    let ui = Ui::for_stdout();
    let args = match cli::parse(std::env::args().skip(1), cli::default_ioc()) {
        Ok(a) => a,
        Err(Rejection::HelpRequested) => {
            emit(&cli::usage());
            return ProcExit::from(0);
        }
        Err(Rejection::VersionRequested) => {
            emit(&about(&ui));
            return ProcExit::from(0);
        }
        Err(e) => {
            eprintln!("polinrider: {e}");
            return ProcExit::from(ExitCode::CouldNotRun.code() as u8);
        }
    };

    // Not a scan: no indicator set, no host. Settled before either is read.
    if args.command == Command::PurgeEvidence {
        emit(&format!(
            "{}{}\n",
            ui.banner(&cli::version()),
            support_line(ui)
        ));
        return purge_evidence(&args, ui);
    }

    let ind = match Indicators::load(&args.ioc) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("polinrider: {e}");
            return ProcExit::from(ExitCode::CouldNotRun.code() as u8);
        }
    };

    // The host is settled before anything is printed or walked. Supplied state
    // that does not load, or a platform whose live checks are not built, is a
    // scan that cannot run, not one that runs with a third of it missing.
    let host: Option<Box<dyn Host>> = if args.fs_only || args.command == Command::Clean {
        None
    } else if let Some(dir) = &args.host_state {
        match Snapshot::load(dir) {
            Ok(s) => Some(Box::new(s)),
            Err(e) => {
                eprintln!("polinrider: {e}");
                return ProcExit::from(ExitCode::CouldNotRun.code() as u8);
            }
        }
    } else {
        match LiveHost::new(&args.home) {
            Ok(h) => Some(Box::new(h)),
            // The guided flow can still check directories, and says that
            // "this computer" is not on offer.
            Err(_) if args.command == Command::Guide => None,
            Err(e) => {
                eprintln!("polinrider: {e}");
                return ProcExit::from(ExitCode::CouldNotRun.code() as u8);
            }
        }
    };
    let host = host.as_deref();

    // The wordmark, on every run. On the console only: a report file is read
    // by tools and attached to tickets, and has no use for it.
    emit(&format!(
        "{}{}\n",
        ui.banner(&cli::version()),
        support_line(ui)
    ));

    if args.command == Command::Guide {
        return guided(&args, &ind, host, ui);
    }

    let clean = args.command == Command::Clean;
    let out = opening(&args, host);

    // The report is written as the scan goes, so a scan that is stopped or
    // dies has saved what it found. In the home directory unless told where,
    // as the guided flow does. ADR-0059.
    let report_path = args.report.clone().unwrap_or_else(|| {
        args.home.join(format!(
            "polinrider-report-{}.txt",
            polinrider::quarantine::stamp(now())
        ))
    });
    emit(&ui.paint(&out));

    // A check that moves nothing can continue one that stopped. ADR-0060.
    let run = progress::Run {
        version: cli::version(),
        indicators: progress::indicators_digest(&args.ioc),
        mode: "check".into(),
        options: check_options(&args),
        roots: args.roots.clone(),
        report: report_path.clone(),
    };
    let resumable = !clean && !args.apply;
    let (earlier, continued) = if resumable {
        decide(&args, &run, &ui)
    } else {
        (None, None)
    };
    let offset = continued.as_ref().map(|_| progress::utc_offset());
    if let (Some(p), Some(offset)) = (&continued, offset) {
        emit(&ui.paint(&format!("{}\n", progress::continuing(p, offset).join("\n"))));
    }
    let resume = continued.as_ref().and_then(progress::Progress::resume);

    // Its first line says the scan is in progress until the verdict is
    // written, so a report left by a killed scan never reads as a result.
    let (title, body) = out.split_once('\n').unwrap_or((&out, ""));
    let title = title.to_string();
    let mut file = Report::create(
        &report_path,
        &format!("{title}, in progress. The full report replaces this when the scan ends.\n{body}"),
    );
    let saved = format!(
        "\n  Findings are saved as they are found:\n  {}\n",
        shown(&report_path, &args.home)
    );
    emit(&ui.paint(&saved));
    file.write(&saved);

    let scope = Scope {
        roots: &args.roots,
        ioc_dir: &args.ioc,
        ind: &ind,
        home: if clean { None } else { Some(&args.home) },
        // Under --fs-only, $HOME is this machine's and is not read; a home
        // named with --home is part of the disk being checked. ADR-0069.
        home_read: !args.fs_only || args.home_named,
        git_all: args.git_all,
        no_git: args.no_git,
        host,
        on_infected_config: if clean {
            OnInfectedConfig::Strip
        } else {
            OnInfectedConfig::Report
        },
        report: Some(&report_path),
        resume: resume.as_ref(),
    };

    // Asked not to sleep for as long as the scan runs.
    let awake = Awake::hold();
    let mut painter = Painter { ui: &ui, drawn: 0 };
    let mut on_screen = Screen::new(&args.roots, ui.live).beating();
    let mut in_file = Screen::new(&args.roots, false);
    if resume.is_some() {
        on_screen = on_screen.resumed();
        in_file = in_file.resumed();
    }
    let mut keeper = resumable.then(|| progress::Keeper::new(&run, earlier, now()));
    let mut tell = |event: Event| {
        painter.frame(&on_screen.event(&event));
        file.lines(&in_file.event(&event).lines);
        if let Some(k) = keeper.as_mut() {
            k.event(&event, now());
        }
    };

    let v = if args.apply {
        let mut q = match Quarantine::<Apply>::create(&args.quarantine) {
            Ok(q) => q,
            Err(e) => {
                eprintln!(
                    "polinrider: cannot create {}: {e}",
                    args.quarantine.display()
                );
                return ProcExit::from(ExitCode::CouldNotRun.code() as u8);
            }
        };
        let v = scan::run_watched(&scope, &mut Sink::Apply(&mut q), &mut tell);
        if let Err(e) = q.write_manifest() {
            eprintln!("polinrider: could not write the quarantine manifest: {e}");
        }
        v
    } else {
        let q = Quarantine::<DryRun>::new(&args.quarantine);
        scan::run_watched(&scope, &mut Sink::Dry(&q), &mut tell)
    };
    drop(awake);
    painter.frame(&Frame::default());

    let closing = format!(
        "{}{}",
        scan::result(&v),
        scan::next_steps(
            &v,
            &Run {
                command: args.command.name(),
                scope_flags: &args.scope_flags,
                roots: &args.roots,
                applied: args.apply,
                quarantine: &args.quarantine,
            }
        )
    );
    emit(&ui.paint(&format!("{}{closing}", scan::render(&v, Target::Console))));
    let resumed = match (&continued, v.skipped(), offset) {
        (Some(p), Some(skipped), Some(offset)) => progress::resumed_section(p, skipped, offset),
        _ => String::new(),
    };
    file.write(&format!(
        "{resumed}{}{}{closing}",
        scan::step_times(&v),
        scan::render(&v, Target::Report)
    ));
    file.finish(&title);
    if let Some(k) = keeper {
        k.finish();
    }
    said_report(&file);
    ProcExit::from(v.exit_code().code() as u8)
}

/// What, besides the folders, decides what a check looks at. A check
/// continues only one whose options were the same.
fn check_options(args: &cli::Args) -> Vec<String> {
    let host = match (&args.host_state, args.fs_only) {
        (_, true) => "fs-only".to_string(),
        (Some(dir), false) => format!("host-state {}", dir.display()),
        (None, false) => "this machine".to_string(),
    };
    let mut options = vec![host, format!("home {}", args.home.display())];
    if args.git_all {
        options.push("git-all".into());
    }
    if args.no_git {
        options.push("no-git".into());
    }
    options
}

/// Whether to continue an earlier check: with --resume, yes; with --fresh,
/// no; on a live terminal, asked; into a pipe, no, and said. Returns the
/// earlier progress file this run supersedes when it continues it, and that
/// check. One that is not continued is removed: this run replaces it.
fn decide(
    args: &cli::Args,
    run: &progress::Run,
    ui: &Ui,
) -> (Option<PathBuf>, Option<progress::Progress>) {
    use progress::Earlier;
    let say = |lines: Vec<String>| emit(&ui.paint(&format!("{}\n", lines.join("\n"))));
    match progress::find(run) {
        Earlier::Usable { progress, path } => {
            let go = if args.fresh {
                false
            } else if args.resume {
                true
            } else if ui.live && std::io::stdin().is_terminal() {
                say(progress::question(&progress, progress::utc_offset()));
                ask_yes_no()
            } else {
                say(progress::not_asked());
                false
            };
            if go {
                return (Some(path), Some(*progress));
            }
            let _ = std::fs::remove_file(path);
        }
        Earlier::Refused { why, path } => {
            if !args.fresh {
                say(progress::refused(&why));
            }
            let _ = std::fs::remove_file(path);
        }
        Earlier::None => {
            if args.resume {
                say(progress::nothing_to_resume());
            }
        }
    }
    (None, None)
}

/// A yes or a no, typed as a word. The end of input is a no: nothing is
/// skipped without a yes.
fn ask_yes_no() -> bool {
    loop {
        emit("  > ");
        let mut answer = String::new();
        match std::io::stdin().read_line(&mut answer) {
            Ok(0) | Err(_) => return false,
            Ok(_) => {}
        }
        match answer.trim().to_ascii_lowercase().as_str() {
            "yes" | "y" => return true,
            "no" | "n" => return false,
            _ => emit("\n  Type yes or no.\n"),
        }
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A path under the home directory as `~/...`, anything else whole.
fn shown(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if !rest.as_os_str().is_empty() => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

/// A report that could not be written in full is said once, at the end.
fn said_report(file: &Report) {
    if let Some(e) = file.error() {
        eprintln!("polinrider: could not write {}: {e}", file.path().display());
    }
}

/// The scan screen on the console: lines for good, and on a live terminal a
/// region drawn over in place below them.
struct Painter<'a> {
    ui: &'a Ui,
    drawn: usize,
}

impl Painter<'_> {
    fn frame(&mut self, frame: &Frame) {
        let mut out = String::new();
        if self.drawn > 0
            && (!frame.lines.is_empty() || !frame.region.is_empty() || frame == &Frame::default())
        {
            // Back up over the region and clear to the end of the screen.
            out.push_str(&format!("\x1b[{}A\x1b[J", self.drawn));
            self.drawn = 0;
        }
        for line in &frame.lines {
            out.push_str(&self.ui.paint(line));
            out.push('\n');
        }
        if self.ui.live {
            for line in &frame.region {
                out.push_str(&self.ui.paint(line));
                out.push('\n');
            }
            self.drawn = frame.region.len();
        }
        if !out.is_empty() {
            emit(&out);
        }
    }
}

/// The name people call the system this binary was built for.
fn system_name() -> &'static str {
    match std::env::consts::OS {
        "linux" => "Linux",
        "macos" => "macOS",
        "windows" => "Windows",
        other => other,
    }
}

/// The opening of a report, in sentences: what was detected, what kind of run
/// this is, and whether anything will be changed. Said before the first
/// finding, because "did that just move my files" is the wrong thing to be
/// wondering while reading a result. The same text opens the report file.
fn opening(args: &cli::Args, host: Option<&dyn Host>) -> String {
    let clean = args.command == Command::Clean;
    let mut out = format!("PolinRider local {}\n\n", args.command.name());

    out.push_str(&format!("  Detected a {} system.\n", system_name()));
    out.push_str(match (clean, host) {
        (true, _) => "  A clean of the directories below and nothing else. This machine is not examined.\n",
        (false, Some(h)) if h.is_live() => "  A local check: this machine, and the directories below.\n",
        (false, Some(_)) => "  A check of supplied host state, and the directories below. NOT this machine.\n",
        (false, None) => "  A check of files only (--fs-only). Processes, sockets and login items are not read.\n",
    });
    out.push_str(&match (args.apply, clean) {
        (false, _) => {
            "  DRY RUN, read-only. No changes will be made at this stage.\n".to_string()
        }
        (true, false) => format!(
            "  APPLY. Confirmed artifacts will be moved to quarantine. Nothing is deleted.\n  Originals go to {}\n",
            args.quarantine.display()
        ),
        (true, true) => format!(
            "  APPLY. Appended payloads will be stripped in place and other confirmed artifacts moved to quarantine. Nothing is deleted.\n  Originals go to {}\n",
            args.quarantine.display()
        ),
    });

    out.push_str(&format!(
        "\n  directories  {}\n",
        args.roots
            .iter()
            .map(|r| r.display().to_string())
            .collect::<Vec<_>>()
            .join("\n               ")
    ));
    out.push_str(&format!(
        "  host state   {}\n",
        match host {
            Some(h) => h.describe(),
            None if clean => "not read".to_string(),
            None => "not read, --fs-only".to_string(),
        }
    ));
    out
}

fn write_report(path: &Path, body: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(path, body)
}

/// What `--version` prints: the banner, then which build this is and what it
/// can match. Counts, not paths: where the indicator files live is of no use
/// to somebody checking what they have, and how many there are is.
fn about(ui: &Ui) -> String {
    let mut out = ui.banner(&cli::version());
    out.push('\n');
    out.push_str(&ui.fact("version", &ui.accent(cli::VERSION)));
    out.push_str(&ui.fact(
        "build",
        &match cli::commit() {
            Some(commit) => ui.bold(commit),
            None => ui.dim("not recorded"),
        },
    ));
    out.push_str(&ui.fact("platform", std::env::consts::OS));
    match Indicators::load(&cli::default_ioc()) {
        Ok(i) => {
            let sep = if ui.unicode { " · " } else { ", " };
            let count = |n: usize, what: &str| format!("{} {what}", ui.accent(&n.to_string()));
            let counts = [
                count(i.strong.len(), "strong"),
                count(i.bad_packages.len(), "packages"),
                count(i.bad_releases.len(), "package releases"),
                count(i.network.len(), "network"),
                count(i.implant_names.len(), "implant names"),
                count(i.weak.len(), "weak"),
            ];
            out.push_str(&ui.fact("indicators", &counts.join(sep)));
        }
        // The one case where the location matters: it is what has to be fixed.
        Err(e) => {
            out.push_str(&ui.fact(
                "indicators",
                &ui.alarm("NOT USABLE. Every scan will be refused."),
            ));
            out.push_str(&ui.fact("", &e.to_string()));
        }
    }
    out
}

/// The terminal, as the guided flow sees it.
struct Terminal {
    ui: Ui,
    /// Lines of the progress block now on screen, to be drawn over.
    drawn: usize,
}

/// Is a person at the keyboard? A terminal on both ends, and not a CI run
/// or the GitHub action, where nobody is there to read an ask or answer one.
fn interactive(ui: Ui) -> bool {
    ui.live
        && std::io::stdin().is_terminal()
        && std::env::var_os("CI").is_none()
        && std::env::var_os("GITHUB_ACTIONS").is_none()
}

/// The support line under the banner, or nothing when nobody is there to see it.
fn support_line(ui: Ui) -> String {
    if interactive(ui) {
        ui.support()
    } else {
        String::new()
    }
}

/// Open a web page in the default browser. The URL is an argument to the
/// opener, never a shell: nothing in it is interpreted.
fn open_url(url: &str) -> bool {
    use std::process::{Command as Run, Stdio};
    let mut run = if cfg!(target_os = "macos") {
        Run::new("open")
    } else if cfg!(windows) {
        let mut run = Run::new("rundll32");
        run.arg("url.dll,FileProtocolHandler");
        run
    } else {
        Run::new("xdg-open")
    };
    run.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

impl Console for Terminal {
    fn live(&self) -> bool {
        self.ui.live
    }

    fn interactive(&self) -> bool {
        interactive(self.ui)
    }

    fn open(&mut self, url: &str) -> bool {
        open_url(url)
    }

    fn say(&mut self, line: &[Span]) {
        emit(&format!("{}\n", self.ui.line(line)));
    }

    fn progress(&mut self, lines: &[Vec<Span>], last: bool) {
        if !self.ui.live {
            // A pipe or a log gets the finished state once, not every frame.
            if last {
                for line in lines {
                    self.say(line);
                }
            }
            return;
        }
        let mut frame = String::new();
        if self.drawn > 0 {
            // Back up over the previous frame, and clear what is below: the
            // next frame may be shorter, or empty.
            frame.push_str(&format!("\x1b[{}A\x1b[J", self.drawn));
        }
        for line in lines {
            // Clear the line, then draw it.
            frame.push_str(&format!("\x1b[2K{}\n", self.ui.line(line)));
        }
        emit(&frame);
        self.drawn = if last { 0 } else { lines.len() };
    }

    fn ask(&mut self) -> Option<String> {
        emit(&format!("  {} ", self.ui.accent(">")));
        let mut line = String::new();
        match std::io::stdin().lock().read_line(&mut line) {
            // Zero bytes is the end of input, which is not the same as an
            // empty line and must not be read as one.
            Ok(0) | Err(_) => {
                emit("\n");
                None
            }
            Ok(_) => Some(line.trim().to_string()),
        }
    }
}

/// `--purge-evidence`: one question, and the only thing this tool deletes:
/// its own copies of repositories, and only from a folder that holds
/// nothing else. ADR-0046.
fn purge_evidence(args: &cli::Args, ui: Ui) -> ProcExit {
    let dir = args
        .evidence
        .clone()
        .unwrap_or_else(remote::default_evidence_dir);
    let shown = polinrider::verdict::clean(&dir.display().to_string());
    let exit = |code: ExitCode| ProcExit::from(code.code() as u8);
    let refused = |why: remote::PurgeRefusal| {
        emit("  Not deleted.\n\n");
        for line in why.to_string().lines() {
            emit(&format!("  {}\n", polinrider::verdict::clean(line)));
        }
        emit("\n  Nothing was deleted.\n\n");
        exit(ExitCode::CouldNotRun)
    };
    let nothing = || {
        emit(&format!(
            "  Nothing to delete. There are no copies in {shown}.\n\n"
        ));
        exit(ExitCode::Clean)
    };
    let (copies, bytes) = match remote::plan_purge(&dir) {
        Ok(remote::Purge::Nothing) => return nothing(),
        Ok(remote::Purge::Copies { copies, bytes }) => (copies, bytes),
        Err(why) => return refused(why),
    };
    let held = format!(
        "{copies} {}, {}",
        if copies == 1 {
            "repository copy"
        } else {
            "repository copies"
        },
        remote::size(bytes)
    );
    emit(&format!(
        "  Delete the repository copies polinrider kept.\n\n  Folder   {shown}\n  Holds    {held}\n\n  These copies hold live malware. They are also the only copy of the\n  commits from before the attack, if a restore is still to be done.\n\n  Delete them? Type yes or no.\n"
    ));
    let mut terminal = Terminal { ui, drawn: 0 };
    loop {
        emit("\n");
        match terminal.ask().map(|a| a.to_ascii_lowercase()) {
            // Only the whole word. This is the one delete.
            Some(a) if a == "yes" => break,
            Some(a) if matches!(a.as_str(), "no" | "n" | "q" | "quit") => {
                emit("\n  Left as it is. Nothing was deleted.\n\n");
                return exit(ExitCode::Clean);
            }
            None => {
                emit("\n  Input ended. Nothing was deleted.\n\n");
                return exit(ExitCode::CouldNotRun);
            }
            Some(_) => emit("\n  Type yes or no. Nothing happens until you do.\n"),
        }
    }
    // Read again: the answer may have come long after the question, and the
    // folder must still hold nothing but copies when it is deleted.
    match remote::plan_purge(&dir) {
        Ok(remote::Purge::Copies { .. }) => {}
        Ok(remote::Purge::Nothing) => return nothing(),
        Err(why) => return refused(why),
    }
    match remote::purge(&dir) {
        Ok(()) => {
            emit(&format!(
                "\n  Deleted. {copies} {}, {}.\n\n",
                if copies == 1 { "copy" } else { "copies" },
                remote::size(bytes)
            ));
            exit(ExitCode::Clean)
        }
        Err(e) => {
            emit(&format!(
                "\n  Could not delete all of it: {e}\n  Part of {shown} may be left. Run polinrider --purge-evidence again.\n\n"
            ));
            exit(ExitCode::CouldNotRun)
        }
    }
}

fn guided(args: &cli::Args, ind: &Indicators, host: Option<&dyn Host>, ui: Ui) -> ProcExit {
    // The screens show a summary, so the whole of it has to be somewhere.
    // A guided run always saves a report, in the home directory unless told
    // where.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let stamp = polinrider::quarantine::stamp(now);
    let report = args
        .report
        .clone()
        .unwrap_or_else(|| args.home.join(format!("polinrider-report-{stamp}.txt")));
    let forge: Box<dyn Forge> = match &args.forge_state {
        Some(dir) => Box::new(Supplied::new(dir)),
        None => Box::new(GitHub),
    };
    let evidence = args
        .evidence
        .clone()
        .unwrap_or_else(remote::default_evidence_dir);
    let session = Session {
        ind,
        ioc_dir: &args.ioc,
        home: &args.home,
        host,
        quarantine: &args.quarantine,
        report: &report,
        system: system_name(),
        unicode: ui.unicode,
        forge: forge.as_ref(),
        evidence: &evidence,
        stamp: &stamp,
    };
    let outcome = guide::run(&session, &mut Terminal { ui, drawn: 0 });
    if let Err(e) = write_report(&report, &outcome.report) {
        eprintln!(
            "polinrider: the report could not be saved to {}: {e}",
            report.display()
        );
    }
    ProcExit::from(outcome.exit.code() as u8)
}
