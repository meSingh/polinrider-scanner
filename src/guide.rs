//! The guided flow: one calm session from "something is wrong" to "here is
//! what was found, what was done about it and what is left for you".
//!
//! Running `polinrider` with no arguments lands here. The person using it has
//! just learned they may have malware on every machine they own, so the flow
//! is built for somebody who is not reading carefully (ADR-0035):
//!
//! - **One question per screen**, with room around it and the answer on a
//!   line of its own.
//! - **Answers are words**: `computer`, `folder`, `yes`, `no`, `details`.
//!   Never a number to match against a list.
//! - **Every step says where you are** and whether it changes anything.
//! - **A summary first**, in plain words. The full list is shown only when
//!   asked for, and is always in the report file.
//!
//! Three rules govern every prompt, each of which exists because the shell
//! version got it wrong once (ADR-0021, ADR-0022, ADR-0024, ADR-0032):
//!
//! - **Only `yes` changes anything.** Enter only ever picks a choice that
//!   reads and never one that writes.
//! - **Only `q` leaves.** A blank line never quits.
//! - **Input that ends, stops.** If stdin closes, the session ends where it
//!   is with nothing further changed, and says so.
//!
//! All reading and printing goes through [`Console`], so a test drives a
//! whole session from a list of answers. Lines are built from [`Span`]s and
//! never from marked-up strings, so a path found on disk is only ever text.

use crate::checks::{OnInfectedConfig, Sink};
use crate::host::Host;
use crate::indicators::Indicators;
use crate::progress;
use crate::quarantine::{Apply, DryRun, Quarantine};
use crate::remote::{Forge, OwnerKind};
use crate::report::Report;
use crate::scan::{self, step_times, Scope, Target};
use crate::screen::Screen;
use crate::ui::{text_of, Span, Tone};
use crate::verdict::{clean, ExitCode, Finding, Kind, Level, Verdict};
use std::path::{Path, PathBuf};

/// Where the session talks and listens.
pub trait Console {
    /// Print one line.
    fn say(&mut self, line: &[Span]);
    /// Show the prompt mark on a line of its own and read one line, trimmed.
    /// `None` when input has ended.
    fn ask(&mut self) -> Option<String>;
    /// Show how far a long job has come. Called many times with the same
    /// number of lines; a terminal redraws them in place. `last` is true for
    /// the final call, which is the only one a log or a pipe needs.
    fn progress(&mut self, lines: &[Vec<Span>], last: bool);
    /// Can lines be drawn over in place? A terminal, yes; a pipe, a log and
    /// a test, no.
    fn live(&self) -> bool {
        false
    }
    /// Is a person at the keyboard: a terminal on both ends and not CI? Only
    /// then does the closing ask for support. A pipe, a log and a test, no.
    fn interactive(&self) -> bool {
        false
    }
    /// Open `url` in the default browser. False when it could not.
    fn open(&mut self, _url: &str) -> bool {
        false
    }
}

/// Where the closing of a clean session points, when someone is there to see it.
pub const SUPPORT_URL: &str = "https://buymeacoffee.com/msingh";

/// Everything a session needs that was decided before it started.
pub struct Session<'a> {
    pub ind: &'a Indicators,
    pub ioc_dir: &'a Path,
    pub home: &'a Path,
    /// This machine's live state, when it can be read. Without it the session
    /// can still check folders.
    pub host: Option<&'a dyn Host>,
    pub quarantine: &'a Path,
    /// Where the full report will be saved. Named on the last screen, because
    /// the screens themselves deliberately do not show everything.
    pub report: &'a Path,
    /// What to call the system this is running on: "Linux", "macOS".
    pub system: &'a str,
    /// Whether the terminal can draw a rule with box characters.
    pub unicode: bool,
    /// GitHub, or something standing in for it.
    pub forge: &'a dyn Forge,
    /// Where copies of repositories are kept while they are checked.
    pub evidence: &'a Path,
    /// When this run started, as `YYYYMMDDTHHMMSSZ`: the date a notice
    /// states, and the name under which a fix keeps what it replaced.
    pub stamp: &'a str,
}

/// What a finished session leaves behind.
pub struct Outcome {
    pub exit: ExitCode,
    /// Every scan of the session in full, for the report file.
    pub report: String,
}

/// What one finished check comes to, for the closing screen.
pub(crate) struct Finished {
    /// The check in one sentence: "GitHub is fixed."
    pub(crate) said: Span,
    /// How many things on its list are still the operator's.
    pub(crate) left: usize,
    /// What its report lists: "every finding".
    pub(crate) listed: &'static str,
    /// Did it end with nothing found or nothing left infected? A review, a
    /// declined fix or anything still on the list is not clear.
    pub(crate) clear: bool,
}

/// Why a step did not produce a value.
pub(crate) enum Stop {
    /// The operator typed `q`.
    Quit,
    /// Input ended.
    Ended,
    /// The operator typed `back`.
    Back,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum What {
    Computer,
    Folders,
    Organization,
    Account,
    /// This computer first, then GitHub.
    Everything,
}

// --- saying things -----------------------------------------------------------

pub(crate) fn p(text: impl Into<String>) -> Span {
    Span::new(Tone::Plain, text)
}
pub(crate) fn word(text: impl Into<String>) -> Span {
    Span::new(Tone::Accent, text)
}
pub(crate) fn good(text: impl Into<String>) -> Span {
    Span::new(Tone::Good, text)
}
pub(crate) fn warn(text: impl Into<String>) -> Span {
    Span::new(Tone::Warn, text)
}
pub(crate) fn bad(text: impl Into<String>) -> Span {
    Span::new(Tone::Bad, text)
}
pub(crate) fn dim(text: impl Into<String>) -> Span {
    Span::new(Tone::Dim, text)
}
pub(crate) fn strong(text: impl Into<String>) -> Span {
    Span::new(Tone::Strong, text)
}

pub(crate) fn blank(io: &mut dyn Console, lines: usize) {
    for _ in 0..lines {
        io.say(&[]);
    }
}

pub(crate) fn line(io: &mut dyn Console, text: &str) {
    io.say(&[p(text)]);
}

pub(crate) fn read(io: &mut dyn Console) -> Result<String, Stop> {
    blank(io, 1);
    match io.ask() {
        None => Err(Stop::Ended),
        Some(answer) => {
            let answer = answer.to_ascii_lowercase();
            if answer == "q" || answer == "quit" {
                Err(Stop::Quit)
            } else {
                Ok(answer)
            }
        }
    }
}

/// The top of a step: where you are, what it is, and whether it changes
/// anything.
pub(crate) fn header(
    io: &mut dyn Console,
    session: &Session,
    step: usize,
    title: &str,
    reads_only: bool,
) {
    let rule = if session.unicode { "─" } else { "-" }.repeat(56);
    blank(io, 2);
    io.say(&[dim(format!("  {rule}"))]);
    io.say(&[
        strong(format!("  STEP {step} OF 4")),
        p(format!("   {title}")),
    ]);
    io.say(&[dim(format!("  {rule}"))]);
    if reads_only {
        blank(io, 1);
        io.say(&[dim("  Nothing is changed in this step.")]);
    }
    blank(io, 2);
}

/// A path as somebody would say it: under the home directory it starts `~`.
/// Cleaned, because it came off a disk.
pub(crate) fn tilde(path: &Path, home: &Path) -> String {
    let shown = match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    };
    clean(&shown)
}

/// 48210 as 48,210.
pub(crate) fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub(crate) fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// 4 as Four, for a count said at the start of a sentence. Past ten, digits.
pub(crate) fn in_words(n: usize) -> String {
    const WORDS: [&str; 11] = [
        "No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
    ];
    WORDS
        .get(n)
        .map_or_else(|| n.to_string(), |w| (*w).to_string())
}

/// The line above the last screen's list: "Four things are still yours, in
/// order:".
pub(crate) fn still_yours(n: usize) -> Vec<Span> {
    vec![p(if n == 1 {
        "  One thing is still yours:".to_string()
    } else {
        format!("  {} things are still yours, in order:", in_words(n))
    })]
}

/// One line of what a check did, under a label: `checked    48 files ...`.
pub(crate) fn row(label: &str, value: Span) -> Vec<Span> {
    vec![p(format!("      {label:<11}")), value]
}

/// How far a long job has come, in the words the progress screen uses.
pub(crate) struct Meter<'a> {
    pub(crate) done: usize,
    pub(crate) total: usize,
    /// What is being worked on now.
    pub(crate) now: &'a str,
    /// What has been got through so far: "96 branches checked".
    pub(crate) so_far: String,
    /// What has been found so far, when anything has.
    pub(crate) found: Option<String>,
}

/// The standard progress screen, the same for every long job: a bar, what it
/// is on, what it has found so far and how long it has run. Always the same
/// number of lines, so a terminal can redraw it in place.
pub(crate) fn meter(m: &Meter, seconds: u64, unicode: bool) -> Vec<Vec<Span>> {
    const WIDTH: usize = 36;
    // Nothing to do is a full bar, not a division by zero.
    let filled = (m.done * WIDTH)
        .checked_div(m.total)
        .map_or(WIDTH, |cells| cells.min(WIDTH));
    let (full, empty) = if unicode { ("█", "░") } else { ("#", ".") };
    let running = match seconds / 60 {
        0 => "less than a minute".to_string(),
        minutes => count(
            usize::try_from(minutes).unwrap_or(usize::MAX),
            "minute",
            "minutes",
        ),
    };
    vec![
        vec![
            p("      "),
            word(full.repeat(filled)),
            dim(empty.repeat(WIDTH - filled)),
            p(format!("   {} of {}", m.done, m.total)),
        ],
        vec![],
        vec![p(format!(
            "      now        {}",
            if m.done == m.total {
                "finished".to_string()
            } else {
                clean(m.now)
            }
        ))],
        vec![p(format!("      so far     {}", m.so_far))],
        vec![
            p("                 "),
            match &m.found {
                None => dim("nothing found yet"),
                Some(found) => bad(found.clone()),
            },
        ],
        vec![p(format!("      running    {running}"))],
    ]
}

// --- the session -------------------------------------------------------------

/// Run a session. Never panics on bad input and never writes without a yes.
pub fn run(session: &Session, io: &mut dyn Console) -> Outcome {
    let mut report = String::from("PolinRider guided check\n");
    io.say(&[word(format!("  {} detected.", session.system))]);
    io.say(&[good("  Nothing will be changed unless you type yes.")]);

    let mut worst: Option<ExitCode> = None;
    let mut finished: Vec<Finished> = Vec::new();
    match steps(session, io, &mut report, &mut worst, &mut finished) {
        Ok(()) => {
            closing(session, io, &finished);
            if io.interactive() && all_clean(&finished, worst) {
                support(io);
            }
        }
        Err(Stop::Quit) => {
            blank(io, 2);
            line(io, "  Stopped. Nothing further was changed.");
        }
        Err(Stop::Ended) => {
            blank(io, 2);
            line(
                io,
                "  Input ended. Stopped here, and nothing further was changed.",
            );
        }
        Err(Stop::Back) => {}
    }

    let exit = match worst {
        Some(code) => code,
        None => {
            // An incomplete run is not a clean one.
            line(
                io,
                "  Nothing was checked, so this says nothing about whether you are infected.",
            );
            ExitCode::CouldNotRun
        }
    };
    blank(io, 1);
    Outcome { exit, report }
}

fn steps(
    session: &Session,
    io: &mut dyn Console,
    report: &mut String,
    worst: &mut Option<ExitCode>,
    finished: &mut Vec<Finished>,
) -> Result<(), Stop> {
    // --- 1: what. A step that is backed out of returns here. --------------
    let mut last = loop {
        let what = choose_what(session, io)?;
        match track(session, what, io, report, worst) {
            Err(Stop::Back) => continue,
            Err(stop) => return Err(stop),
            Ok(done) => {
                finished.extend(done);
                break what;
            }
        }
    };
    let mut computer_done = matches!(last, What::Computer | What::Everything);

    // --- then the check that usually comes next, until done ---------------
    while let Some(next) = offer_next(session, io, last, computer_done)? {
        match track(session, next, io, report, worst) {
            // back, from a later check, returns to the offer.
            Err(Stop::Back) => {}
            Err(stop) => return Err(stop),
            Ok(done) => {
                finished.extend(done);
                last = next;
                computer_done |= next == What::Computer;
            }
        }
    }
    Ok(())
}

/// One check, steps 2 to 4. Its result is weighed against the session's,
/// never written over it: a later clean check does not take back a payload.
fn track(
    session: &Session,
    what: What,
    io: &mut dyn Console,
    report: &mut String,
    worst: &mut Option<ExitCode>,
) -> Result<Option<Finished>, Stop> {
    let mut theirs: Option<ExitCode> = None;
    let outcome = match what {
        What::Computer | What::Everything => {
            local(session, What::Computer, io, report, &mut theirs).map(Some)
        }
        What::Folders => local(session, what, io, report, &mut theirs).map(Some),
        What::Organization => {
            crate::guide_github::run(session, OwnerKind::Organization, io, report, &mut theirs)
        }
        What::Account => {
            crate::guide_github::run(session, OwnerKind::Account, io, report, &mut theirs)
        }
    };
    *worst = worse(*worst, theirs);
    outcome
}

/// Under the last screen's list: the check that usually comes next, as a
/// word to type, or done. After GitHub that is this computer; after this
/// computer or a folder it is GitHub. `None` is done, and so is q here,
/// since nothing is left to stop.
fn offer_next(
    session: &Session,
    io: &mut dyn Console,
    last: What,
    computer_done: bool,
) -> Result<Option<What>, Stop> {
    let computer = session.host.is_some() && !computer_done;
    let github = matches!(last, What::Computer | What::Everything | What::Folders) || computer_done;
    if !computer && !github {
        return Ok(None);
    }
    // Wide enough for "organization" when it is on the screen.
    let width = if github { 15 } else { 12 };
    let choice = |io: &mut dyn Console, name: &str, about: &[&str]| {
        for (n, text) in about.iter().enumerate() {
            io.say(&[
                if n == 0 {
                    word(format!("      {name:<width$}"))
                } else {
                    p(" ".repeat(6 + width))
                },
                p(*text),
            ]);
        }
        blank(io, 1);
    };
    blank(io, 3);
    if computer {
        choice(io, "computer", &["Check this computer now."]);
    }
    if github {
        choice(
            io,
            "organization",
            &["Every repository and branch of a", "GitHub organization."],
        );
        choice(io, "account", &["Every repository you own on GitHub."]);
    }
    choice(io, "done", &["Finish here."]);
    let words = match (computer, github) {
        (true, true) => "computer, organization, account or done",
        (true, false) => "computer or done",
        _ => "organization, account or done",
    };
    io.say(&[p(format!("  Type {words}."))]);
    loop {
        let answer = match read(io) {
            Err(Stop::Quit) => return Ok(None),
            other => other?,
        };
        match answer.as_str() {
            "computer" | "c" if computer => return Ok(Some(What::Computer)),
            "organization" | "organisation" | "org" | "o" if github => {
                return Ok(Some(What::Organization))
            }
            "account" | "a" if github => return Ok(Some(What::Account)),
            "done" | "d" => return Ok(None),
            _ => {
                blank(io, 1);
                io.say(&[warn(format!("  Type {words}. q quits."))]);
            }
        }
    }
}

/// The end of a session that ran to its end: what it all came to, what is
/// left, and where the list is. It ends on a sentence, not on a prompt.
/// Did the session end with nothing left to do? Every check clear, the last
/// with an empty list, and at least one check that ran. Only then does the
/// closing ask for support: never over a review, a declined fix or a failure.
fn all_clean(finished: &[Finished], worst: Option<ExitCode>) -> bool {
    finished.last().is_some_and(|l| l.left == 0)
        && finished.iter().all(|f| f.clear)
        && worst.is_some_and(|c| c != ExitCode::CouldNotRun)
}

/// The one ask for support, after a clean session with someone at the
/// keyboard. Anything but yes exits; the exit code is the session's either way.
fn support(io: &mut dyn Console) {
    blank(io, 2);
    line(io, "  All clean. I keep this tool current on my own.");
    line(io, "  If it saved you a bad day, you can buy me a coffee.");
    blank(io, 1);
    io.say(&[
        p("  Type "),
        word("yes"),
        p(" to open buymeacoffee.com/msingh, or press Enter to exit."),
    ]);
    if matches!(read(io).as_deref(), Ok("yes" | "y")) && !io.open(SUPPORT_URL) {
        line(io, &format!("  Open {SUPPORT_URL} in your browser."));
    }
}

fn closing(session: &Session, io: &mut dyn Console, finished: &[Finished]) {
    let Some(last) = finished.last() else {
        return;
    };
    let rule = if session.unicode { "─" } else { "-" }.repeat(56);
    blank(io, 2);
    io.say(&[dim(format!("  {rule}"))]);
    blank(io, 1);
    let mut said = vec![p("  Finished.")];
    for f in finished {
        said.push(p(" "));
        said.push(f.said.clone());
    }
    if last.left > 0 {
        said.push(p(format!(
            " {} still yours.",
            if last.left == 1 {
                "One step is".to_string()
            } else {
                format!("{} steps are", in_words(last.left))
            }
        )));
    }
    io.say(&said);
    blank(io, 1);
    let report = tilde(session.report, session.home);
    if last.left > 0 {
        line(io, &format!("  The list, with {}:", last.listed));
        line(io, &format!("  {report}"));
        blank(io, 1);
        line(io, "  Run polinrider again after each step.");
    } else {
        line(io, &format!("  The report: {report}"));
        blank(io, 1);
        line(
            io,
            "  Indicators change every week. Check again after an update.",
        );
    }
}

/// The more serious of two results. Confirmed outranks everything: a check
/// that could not finish does not take back a payload that was found.
fn worse(a: Option<ExitCode>, b: Option<ExitCode>) -> Option<ExitCode> {
    let rank = |code: ExitCode| match code {
        ExitCode::Clean => 0,
        ExitCode::Review => 1,
        ExitCode::CouldNotRun => 2,
        ExitCode::Confirmed => 3,
    };
    match (a, b) {
        (Some(a), Some(b)) => Some(if rank(b) > rank(a) { b } else { a }),
        (a, b) => a.or(b),
    }
}

/// Whether to continue an unfinished guided check of the same folders: the
/// question, or why it cannot be. Returns the earlier progress file this run
/// supersedes, and the check it continues. One not continued is removed.
fn earlier_check(
    io: &mut dyn Console,
    run: &progress::Run,
) -> Result<(Option<PathBuf>, Option<progress::Progress>), Stop> {
    match progress::find(run) {
        progress::Earlier::Usable { progress, path } => {
            blank(io, 1);
            line(io, "  An earlier check of these folders did not finish.");
            line(
                io,
                &format!(
                    "  It started on {} and stopped in step {}, after {} files.",
                    progress::when(progress.started, progress::utc_offset(), false),
                    progress.step,
                    thousands(progress.files)
                ),
            );
            blank(io, 1);
            line(io, "  Continue from where it stopped?");
            blank(io, 1);
            io.say(&[
                p("  Type "),
                word("yes"),
                p(" to carry on from there, and redo the quick checks."),
            ]);
            io.say(&[
                p("  Type "),
                word("no"),
                p(" to start again from the beginning."),
            ]);
            loop {
                match read(io)?.as_str() {
                    "yes" | "y" => return Ok((Some(path), Some(*progress))),
                    "no" | "n" => {
                        let _ = std::fs::remove_file(path);
                        return Ok((None, None));
                    }
                    _ => {
                        blank(io, 1);
                        io.say(&[warn("  Type yes or no. q quits.")]);
                    }
                }
            }
        }
        progress::Earlier::Refused { why, path } => {
            for l in progress::refused(&why) {
                line(io, &l);
            }
            let _ = std::fs::remove_file(path);
            Ok((None, None))
        }
        progress::Earlier::None => Ok((None, None)),
    }
}

/// This computer, or folders on it: steps 2 to 4.
fn local(
    session: &Session,
    what: What,
    io: &mut dyn Console,
    report: &mut String,
    worst: &mut Option<ExitCode>,
) -> Result<Finished, Stop> {
    let roots = choose_roots(session, what, io)?;

    // An unfinished guided check of the same folders can be continued: asked
    // here, in the flow's own words. ADR-0060.
    let run = progress::Run {
        version: crate::cli::version(),
        indicators: progress::indicators_digest(session.ioc_dir),
        mode: "guide".into(),
        options: vec![
            if what == What::Computer {
                "this computer".into()
            } else {
                "folders".into()
            },
            format!("home {}", session.home.display()),
        ],
        roots: roots.clone(),
        report: session.report.to_path_buf(),
    };
    let (earlier, continued) = earlier_check(io, &run)?;
    let offset = continued.as_ref().map(|_| progress::utc_offset());
    if let (Some(p), Some(offset)) = (&continued, offset) {
        for l in progress::continuing(p, offset) {
            line(io, &l);
        }
    }
    let resume = continued.as_ref().and_then(progress::Progress::resume);

    let scope = Scope {
        roots: &roots,
        ioc_dir: session.ioc_dir,
        ind: session.ind,
        home: (what == What::Computer).then_some(session.home),
        home_read: true,
        git_all: false,
        no_git: false,
        host: if what == What::Computer {
            session.host
        } else {
            None
        },
        // The dry run is asked what a strip would do, so that the number
        // shown before the question is the number done after it.
        on_infected_config: OnInfectedConfig::Strip,
        report: Some(session.report),
        resume: resume.as_ref(),
    };

    // --- 3: check, and say what was found -----------------------------------
    header(
        io,
        session,
        3,
        if what == What::Computer {
            "Checking this computer"
        } else if roots.len() == 1 {
            "Checking the folder"
        } else {
            "Checking the folders"
        },
        false,
    );
    io.say(&[good("  This only reads. Nothing is changed.")]);
    if what == What::Computer {
        blank(io, 1);
        io.say(&[dim("  A whole home folder can take a few minutes.")]);
    }
    blank(io, 2);
    let dry = Quarantine::<DryRun>::new(session.quarantine);
    // Each finding goes to the screen and to the report file the moment it
    // is made. The full report replaces this file when the session ends.
    let mut file = Report::create(
        session.report,
        "PolinRider guided check, in progress. The full report replaces this when the session ends.\n",
    );
    let mut on_screen = Screen::new(&roots, io.live());
    let mut in_file = Screen::new(&roots, false);
    if resume.is_some() {
        on_screen = on_screen.resumed();
        in_file = in_file.resumed();
    }
    let mut keeper = progress::Keeper::new(&run, earlier, progress::now());
    let found = scan::run_watched(&scope, &mut Sink::Dry(&dry), &mut |event| {
        keeper.event(&event, progress::now());
        let frame = on_screen.event(&event);
        if !frame.lines.is_empty() {
            // Lines for good go above the region: take it down first.
            io.progress(&[], false);
            for l in &frame.lines {
                io.say(&[p(l.clone())]);
            }
        }
        if !frame.region.is_empty() {
            let region: Vec<Vec<Span>> = frame.region.iter().map(|l| vec![p(l.clone())]).collect();
            io.progress(&region, false);
        }
        file.lines(&in_file.event(&event).lines);
    });
    io.progress(&[], true);
    keeper.finish();
    let resumed = match (&continued, found.skipped(), offset) {
        (Some(p), Some(skipped), Some(offset)) => progress::resumed_section(p, skipped, offset),
        _ => String::new(),
    };
    report.push_str(&format!(
        "\nfirst check, read-only\n{resumed}{}{}{}",
        step_times(&found),
        scan::render(&found, Target::Report),
        scan::result(&found)
    ));
    *worst = Some(found.exit_code());

    header(io, session, 3, "What I found", false);
    io.say(&[p(format!(
        "  Checked {} {} in {}{}.",
        thousands(found.files()),
        if found.files() == 1 { "file" } else { "files" },
        count(roots.len(), "folder", "folders"),
        if what == What::Computer {
            ", and this computer"
        } else {
            ""
        }
    ))]);
    blank(io, 2);
    tally(io, &found);

    let mut current: Vec<Finding> = found.findings().cloned().collect();
    let mut declined = 0usize;
    if found.hits() == 0 {
        if found.reviews() > 0 {
            blank(io, 2);
            listing(io, session, &found, Level::Review);
        }
    } else {
        blank(io, 2);
        summary(io, &found, what);
        let fixable = fixable(&found);
        blank(io, 2);
        if fixable.total() == 0 {
            line(io, "  None of these can be fixed for you.");
            line(io, "  The next step says what to do.");
            blank(io, 2);
            io.say(&[p("  Press "), word("Enter"), p(" to continue.")]);
            read(io)?;
        } else if offer(io, session, &found, &fixable)? {
            let after = contain(session, &scope, io, report, &fixable);
            current = after.findings().cloned().collect();
            blank(io, 2);
            io.say(&[p("  Press "), word("Enter"), p(" to continue.")]);
            read(io)?;
        } else {
            declined = fixable.total();
            blank(io, 2);
            line(io, "  Left as it is. Nothing was moved or stripped.");
            blank(io, 2);
            io.say(&[p("  Press "), word("Enter"), p(" to continue.")]);
            read(io)?;
        }
    }

    // --- 4: what to do now --------------------------------------------------
    header(io, session, 4, "What to do now", false);
    let (last, finished) = what_now(session, &found, &current, declined, what, roots.len());
    for spans in &last {
        io.say(spans);
        report.push_str(&text_of(spans));
        report.push('\n');
    }
    Ok(finished)
}

fn choose_what(session: &Session, io: &mut dyn Console) -> Result<What, Stop> {
    header(io, session, 1, "What should I check?", true);
    if session.host.is_some() {
        io.say(&[
            word("      computer"),
            p("       This whole computer: your home folder,"),
        ]);
        line(
            io,
            "                     login items and what is running right now.",
        );
    } else {
        io.say(&[
            dim("      computer"),
            dim("       Not available in this build on this system."),
        ]);
    }
    blank(io, 1);
    io.say(&[
        word("      folder"),
        p("         One folder, repository or drive."),
    ]);
    line(io, "                     Files only.");
    blank(io, 1);
    io.say(&[
        word("      organization"),
        p("   Every repository and branch of a"),
    ]);
    line(io, "                     GitHub organization.");
    blank(io, 1);
    io.say(&[
        word("      account"),
        p("        Every repository you own on GitHub."),
    ]);
    if session.host.is_some() {
        blank(io, 1);
        io.say(&[
            word("      everything"),
            p("     This computer first, then GitHub."),
        ]);
        line(
            io,
            "                     Choose this if you think you were hit.",
        );
    }
    blank(io, 2);
    line(io, "  Type one of the words above, then press Enter.");
    io.say(&[dim("  q quits. Nothing has been changed.")]);

    loop {
        match read(io)?.as_str() {
            "computer" | "c" if session.host.is_some() => return Ok(What::Computer),
            "computer" | "c" => {
                blank(io, 1);
                io.say(&[warn(
                    "  That is not available here. Type one of the others.",
                )]);
            }
            "folder" | "f" => return Ok(What::Folders),
            "organization" | "organisation" | "org" | "o" => return Ok(What::Organization),
            "account" | "a" => return Ok(What::Account),
            "everything" | "e" if session.host.is_some() => return Ok(What::Everything),
            "everything" | "e" => {
                blank(io, 1);
                io.say(&[warn(
                    "  That is not available here. Type one of the others.",
                )]);
            }
            _ => {
                blank(io, 1);
                io.say(&[warn(if session.host.is_some() {
                    "  Type computer, folder, organization, account or everything. q quits."
                } else {
                    "  Type folder, organization or account. q quits."
                })]);
            }
        }
    }
}

/// The folders people usually keep code in, that exist under this home.
fn usual_roots(home: &Path) -> Vec<PathBuf> {
    [
        "Sites",
        "Projects",
        "code",
        "dev",
        "src",
        "projects",
        "work",
        "git",
        "Documents",
    ]
    .iter()
    .map(|d| home.join(d))
    .filter(|d| d.is_dir())
    .collect()
}

fn expand(home: &Path, typed: &str) -> PathBuf {
    match typed.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if typed == "~" => home.to_path_buf(),
        None => PathBuf::from(typed),
    }
}

fn choose_roots(session: &Session, what: What, io: &mut dyn Console) -> Result<Vec<PathBuf>, Stop> {
    header(
        io,
        session,
        2,
        if what == What::Computer {
            "Where should I look?"
        } else {
            "Which folder?"
        },
        true,
    );
    // What Enter accepts. For the computer it is the whole home folder:
    // somebody who wanted one folder would have said folder, and checking a
    // computer by looking in one code directory is the same check twice
    // under two names. For a folder it is the places code usually lives.
    let suggested = if what == What::Computer {
        vec![session.home.to_path_buf()]
    } else {
        usual_roots(session.home)
    };
    if what == What::Computer {
        line(io, "  Your home folder, and everything in it:");
        blank(io, 1);
        io.say(&[p(format!(
            "      {}",
            clean(&session.home.display().to_string())
        ))]);
        blank(io, 2);
        io.say(&[p("  Press "), word("Enter"), p(" to check it.")]);
        line(io, "  Or type a different folder, then press Enter.");
    } else if suggested.is_empty() {
        line(io, "  Type the folder to check, then press Enter.");
    } else {
        line(io, "  I found these code folders in your home folder:");
        blank(io, 1);
        for dir in &suggested {
            io.say(&[p(format!("      {}", tilde(dir, session.home)))]);
        }
        blank(io, 2);
        io.say(&[p("  Press "), word("Enter"), p(" to check these.")]);
        line(io, "  Or type a different folder, then press Enter.");
    }

    let mut roots: Vec<PathBuf> = Vec::new();
    loop {
        // Not lowercased like other answers: this one is a path.
        blank(io, 1);
        let typed = match io.ask() {
            None => return Err(Stop::Ended),
            Some(typed) => typed,
        };
        match typed.to_ascii_lowercase().as_str() {
            "q" | "quit" => return Err(Stop::Quit),
            "back" | "b" => return Err(Stop::Back),
            "" => {
                if !roots.is_empty() {
                    return Ok(roots);
                }
                if !suggested.is_empty() {
                    return Ok(suggested);
                }
                // A blank line with nothing chosen asks again. It does not
                // check nothing and call it clean.
                blank(io, 1);
                io.say(&[warn("  I need a folder to check. Type one, or q to quit.")]);
            }
            _ => {
                let dir = expand(session.home, &typed);
                blank(io, 1);
                if dir.is_dir() {
                    if !roots.contains(&dir) {
                        roots.push(dir.clone());
                    }
                    io.say(&[good("      added  "), p(tilde(&dir, session.home))]);
                    blank(io, 1);
                    io.say(&[
                        p("  Press "),
                        word("Enter"),
                        p(" to start, or type another folder."),
                    ]);
                } else {
                    io.say(&[
                        warn("  That folder does not exist: "),
                        p(tilde(&dir, session.home)),
                    ]);
                    io.say(&[dim("  Type it again. back returns to the first question.")]);
                }
            }
        }
    }
}

// --- step 3: what was found ---------------------------------------------------

/// The two numbers that matter, each with what it means.
fn tally(io: &mut dyn Console, v: &Verdict) {
    if v.hits() == 0 && v.reviews() == 0 {
        io.say(&[
            good("      NOTHING FOUND"),
            p("     clean against today's indicators"),
        ]);
        return;
    }
    if v.hits() > 0 {
        io.say(&[
            bad(format!("      CONFIRMED   {}", v.hits())),
            p("     the PolinRider payload is here"),
        ]);
    } else {
        io.say(&[good("      CONFIRMED   0"), p("     nothing confirmed")]);
    }
    if v.reviews() > 0 {
        io.say(&[
            warn(format!("      TO REVIEW   {}", v.reviews())),
            p("     needs your eyes, may be nothing"),
        ]);
    }
}

/// The same kind however it will be dealt with: two configs are two configs.
fn family(kind: Kind) -> Kind {
    match kind {
        Kind::Config { .. } => Kind::Config { strippable: true },
        other => other,
    }
}

/// Confirmed findings as counts of plain things, in the order first seen.
fn grouped(v: &Verdict, ran_here: bool) -> Vec<(Kind, usize)> {
    let mut groups: Vec<(Kind, usize)> = Vec::new();
    for kind in v.kinds().filter(|k| k.ran_here() == ran_here).map(family) {
        match groups.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, n)) => *n += 1,
            None => groups.push((kind, 1)),
        }
    }
    groups
}

/// What was confirmed, in plain words and without a single path, and the one
/// sentence that says what it means.
fn summary(io: &mut dyn Console, v: &Verdict, what: What) {
    let projects = grouped(v, false);
    let beyond = grouped(v, true);
    if !projects.is_empty() {
        io.say(&[strong("  In your projects")]);
        for (kind, n) in &projects {
            io.say(&[p(format!("      {}", kind.plain(*n)))]);
        }
    }
    if !beyond.is_empty() {
        if !projects.is_empty() {
            blank(io, 1);
        }
        io.say(&[strong(if what == What::Computer {
            "  On this computer"
        } else {
            "  Signs that it has run"
        })]);
        for (kind, n) in &beyond {
            io.say(&[p(format!("      {}", kind.plain(*n)))]);
        }
    }
    blank(io, 1);
    match beyond.first() {
        Some((kind, _)) => io.say(&[bad(format!(
            "  {} means the payload has run {}.",
            kind.evidence(),
            if what == What::Computer {
                "on this computer"
            } else {
                "where these files came from"
            }
        ))]),
        None => {
            line(io, "  The payload is in project files.");
            line(io, "  Nothing here shows that it has run.");
        }
    }
}

/// What a yes would do.
struct Fixable {
    strip: usize,
    moves: usize,
}

impl Fixable {
    fn total(&self) -> usize {
        self.strip + self.moves
    }
}

fn fixable(v: &Verdict) -> Fixable {
    Fixable {
        strip: v
            .kinds()
            .filter(|k| matches!(k, Kind::Config { strippable: true }))
            .count(),
        moves: v.kinds().filter(|k| k.movable()).count(),
    }
}

/// The one question that can change anything. Returns whether the answer was
/// yes. Anything that is not yes, no or details asks again.
fn offer(
    io: &mut dyn Console,
    session: &Session,
    found: &Verdict,
    fixable: &Fixable,
) -> Result<bool, Stop> {
    let of = format!("{} of the {}", fixable.total(), found.hits());
    io.say(&[p(format!("  I can deal with {of} now:"))]);
    blank(io, 1);
    if fixable.strip > 0 {
        io.say(&[p(format!(
            "      strip the payload out of {}",
            count(fixable.strip, "config file", "config files")
        ))]);
    }
    if fixable.moves > 0 {
        io.say(&[p(format!(
            "      move {} into quarantine",
            count(fixable.moves, "file", "files")
        ))]);
    }
    blank(io, 1);
    io.say(&[
        good("  Nothing is deleted."),
        p(" Every original is kept in"),
    ]);
    io.say(&[p(format!("  {}", tilde(session.quarantine, session.home)))]);
    blank(io, 2);
    io.say(&[p("  Type "), word("yes"), p(" to do it.")]);
    io.say(&[
        p("  Type "),
        word("no"),
        p(" to leave everything as it is."),
    ]);
    io.say(&[
        p("  Type "),
        word("details"),
        p(" to see every finding first."),
    ]);

    loop {
        match read(io)?.as_str() {
            "yes" | "y" => return Ok(true),
            "no" | "n" => return Ok(false),
            "details" | "d" => {
                blank(io, 2);
                listing(io, session, found, Level::Hit);
                if found.reviews() > 0 {
                    blank(io, 2);
                    listing(io, session, found, Level::Review);
                }
                blank(io, 2);
                io.say(&[
                    p("  Type "),
                    word("yes"),
                    p(format!(" to deal with {of}, or ")),
                    word("no"),
                    p(" to leave them."),
                ]);
            }
            _ => {
                blank(io, 1);
                io.say(&[warn(
                    "  Type yes, no or details. Nothing happens until you do.",
                )]);
            }
        }
    }
}

/// Every finding of one level: what it is, then where, on two lines.
fn listing(io: &mut dyn Console, session: &Session, v: &Verdict, level: Level) {
    io.say(&[if level == Level::Hit {
        bad("  CONFIRMED")
    } else {
        warn("  TO REVIEW")
    }]);
    for finding in v.findings().filter(|f| f.level == level) {
        blank(io, 1);
        io.say(&[p(format!("      {}", clean(finding.what())))]);
        if let Some(path) = &finding.path {
            io.say(&[dim(format!("      {}", tilde(path, session.home)))]);
        }
    }
}

/// Move and strip, say what was done, and check again. Returns the second
/// check, which is what the last screen is written from.
fn contain(
    session: &Session,
    scope: &Scope,
    io: &mut dyn Console,
    report: &mut String,
    fixable: &Fixable,
) -> Verdict {
    blank(io, 2);
    let mut quarantine = match Quarantine::<Apply>::create(session.quarantine) {
        Ok(q) => q,
        Err(e) => {
            io.say(&[warn(format!(
                "  Could not create {}: {e}",
                tilde(session.quarantine, session.home)
            ))]);
            line(io, "  Nothing was changed.");
            let dry = Quarantine::<DryRun>::new(session.quarantine);
            return scan::run(scope, &mut Sink::Dry(&dry));
        }
    };
    let done = scan::run(scope, &mut Sink::Apply(&mut quarantine));
    if let Err(e) = quarantine.write_manifest() {
        io.say(&[warn(format!(
            "  Could not write the quarantine manifest: {e}"
        ))]);
    }
    report.push_str(&format!(
        "\ncontaining what was found\n{}",
        scan::render(&done, Target::Report)
    ));

    io.say(&[good("  Done.")]);
    blank(io, 1);
    for (from, reason) in quarantine.receipts() {
        io.say(&[
            p(if reason == "stripped-config" {
                "      stripped   "
            } else {
                "      moved      "
            }),
            p(tilde(from, session.home)),
        ]);
    }
    if quarantine.taken() < fixable.total() {
        blank(io, 1);
        io.say(&[warn(format!(
            "  {} could not be moved or stripped. The report says why.",
            fixable.total() - quarantine.taken()
        ))]);
    }

    let dry = Quarantine::<DryRun>::new(session.quarantine);
    let after = scan::run(scope, &mut Sink::Dry(&dry));
    report.push_str(&format!(
        "\nsecond check, after containing\n{}{}",
        scan::render(&after, Target::Report),
        scan::result(&after)
    ));
    blank(io, 2);
    if after.hits() == 0 {
        io.say(&[
            p("  Checked again. "),
            good("No confirmed finding is left in what was checked."),
        ]);
    } else {
        io.say(&[
            p("  Checked again. "),
            bad(format!(
                "{} left.",
                if after.hits() == 1 {
                    "1 confirmed finding is".to_string()
                } else {
                    format!("{} confirmed findings are", after.hits())
                }
            )),
        ]);
        line(
            io,
            if after.hits() == 1 {
                "  It needs you, and the next step says how."
            } else {
                "  They need you, and the next step says how."
            },
        );
    }
    after
}

// --- step 4: what to do now ---------------------------------------------------

/// One thing to do: a title, the files it is about, and a line or two of how.
pub(crate) struct Todo {
    pub(crate) title: String,
    pub(crate) paths: Vec<String>,
    pub(crate) how: Vec<String>,
}

pub(crate) fn todo(title: impl Into<String>, how: &[&str]) -> Todo {
    Todo {
        title: title.into(),
        paths: Vec::new(),
        how: how.iter().map(|h| (*h).to_string()).collect(),
    }
}

/// The paths of the findings of some kinds, as they would be said.
fn paths_of(findings: &[Finding], home: &Path, want: fn(Kind) -> bool) -> Vec<String> {
    findings
        .iter()
        .filter(|f| f.kind.is_some_and(want))
        .filter_map(|f| f.path.as_deref())
        .map(|path| tilde(path, home))
        .collect()
}

/// The last screen, as lines, and what it comes to for the closing screen.
/// Written from what was found at the start and what is still there now.
fn what_now(
    session: &Session,
    found: &Verdict,
    current: &[Finding],
    declined: usize,
    what: What,
    roots: usize,
) -> (Vec<Vec<Span>>, Finished) {
    let mut out: Vec<Vec<Span>> = Vec::new();
    let listed = "every finding";
    let checked = row(
        "checked",
        p(format!(
            "{} {} in {}{}",
            thousands(found.files()),
            if found.files() == 1 { "file" } else { "files" },
            count(roots, "folder", "folders"),
            if what == What::Computer {
                ", and this computer"
            } else {
                ""
            }
        )),
    );

    if found.hits() == 0 {
        if found.reviews() == 0 {
            let said = good(if what == What::Computer {
                "Nothing found on this computer."
            } else if roots == 1 {
                "Nothing found in this folder."
            } else {
                "Nothing found in these folders."
            });
            out.push(vec![p("  "), said.clone()]);
            out.push(vec![]);
            out.push(checked);
            out.push(row("found", p("nothing against today's indicators")));
            out.push(vec![]);
            for text in [
                "  Clean against today's indicators is not proof that nothing",
                "  was ever here. If you had a reason to check, change your",
                "  passwords anyway.",
            ] {
                out.push(vec![dim(text)]);
            }
            return (
                out,
                Finished {
                    said,
                    left: 0,
                    listed,
                    clear: true,
                },
            );
        }
        let said = warn("Nothing is confirmed.");
        out.push(vec![
            p("  "),
            said.clone(),
            p(format!(
                " {} your eyes.",
                if found.reviews() == 1 {
                    "1 thing needs".to_string()
                } else {
                    format!("{} things need", found.reviews())
                }
            )),
        ]);
        out.push(vec![]);
        out.push(checked);
        out.push(row("found", p(format!("{} to review", found.reviews()))));
        let todos = [
            todo(
                "Look at each item listed above",
                &["Ask whether you put it there."],
            ),
            todo(
                "If one of them is not yours, treat it as confirmed",
                &[
                    "Disconnect from the network, and change your passwords",
                    "from a different computer.",
                ],
            ),
        ];
        blank_lines(&mut out, 2);
        out.push(still_yours(todos.len()));
        numbered(&mut out, &todos);
        return (
            out,
            Finished {
                said,
                left: todos.len(),
                listed,
                clear: false,
            },
        );
    }

    let ran_here = found.kinds().any(Kind::ran_here);
    let here = if what == What::Computer {
        "This computer is"
    } else {
        "These folders are"
    };
    let said = if ran_here {
        bad(format!("{here} not safe yet."))
    } else {
        warn("The payload was in your project files.")
    };
    out.push(vec![p("  "), said.clone()]);
    out.push(vec![]);
    out.push(checked);
    out.push(row(
        "found",
        p(if found.reviews() == 0 {
            format!("{} confirmed", found.hits())
        } else {
            format!("{} confirmed, {} to review", found.hits(), found.reviews())
        }),
    ));
    let left_hits = current.iter().filter(|f| f.level == Level::Hit).count();
    let contained = found.hits().saturating_sub(left_hits);
    if contained > 0 {
        out.push(row(
            "contained",
            good(format!(
                "{contained} of {}, originals kept in quarantine",
                found.hits()
            )),
        ));
    }
    if declined > 0 {
        out.push(row(
            "left",
            warn(format!("{declined} in place, as you chose")),
        ));
    }

    let kinds_now: Vec<Kind> = current.iter().filter_map(|f| f.kind).collect();
    let mut todos: Vec<Todo> = Vec::new();

    if kinds_now.iter().any(|k| k.running()) {
        todos.push(todo(
            "Disconnect from the network, now",
            &["Something from the payload is running or connected."],
        ));
    }
    if declined > 0 {
        todos.push(todo(
            format!(
                "Deal with the {} you left in place",
                count(declined, "finding", "findings")
            ),
            &["Run polinrider again and type yes."],
        ));
    }
    let unstrippable = |k: Kind| matches!(k, Kind::Config { strippable: false });
    if kinds_now.iter().any(|k| unstrippable(*k)) {
        let mut t = todo(
            "Replace the config files that could not be cleaned safely",
            &["Delete that clone, and clone it again once GitHub is clean."],
        );
        t.paths = paths_of(current, session.home, unstrippable);
        todos.push(t);
    }
    if kinds_now.contains(&Kind::Package) {
        let mut t = todo(
            "Remove the campaign package",
            &["Delete the dependency, delete node_modules, reinstall."],
        );
        t.paths = paths_of(current, session.home, |k| k == Kind::Package);
        todos.push(t);
    }
    if kinds_now.contains(&Kind::HijackedRelease) {
        let mut t = todo(
            "Change the hijacked package to another release",
            &[
                "The package is real; only the release named in the report is not.",
                "Pin any other release, delete node_modules, reinstall.",
            ],
        );
        t.paths = paths_of(current, session.home, |k| k == Kind::HijackedRelease);
        todos.push(t);
    }
    if kinds_now.contains(&Kind::GitHistory) {
        let mut t = todo(
            "Clean the git history the report names",
            &[
                "Git keeps a copy that a restore, reset or checkout puts back.",
                "Commit the cleaned files, then delete or rewrite each branch named.",
            ],
        );
        t.paths = paths_of(current, session.home, |k| k == Kind::GitHistory);
        todos.push(t);
    }
    if kinds_now.contains(&Kind::StartupFile) {
        let mut t = todo(
            "Edit your shell startup file",
            &["Remove the line that runs the payload."],
        );
        t.paths = paths_of(current, session.home, |k| k == Kind::StartupFile);
        todos.push(t);
    }
    if kinds_now.contains(&Kind::SshKey) {
        todos.push(todo(
            "Remove the attacker's key from ~/.ssh/authorized_keys",
            &[
                "The line is named above and in the report. Then read every",
                "other line: the next build may use another name.",
            ],
        ));
    }
    if kinds_now.contains(&Kind::Crontab) {
        todos.push(todo(
            "Edit your scheduled jobs",
            &["Run crontab -e and remove the line that calls the campaign."],
        ));
    }
    if kinds_now.contains(&Kind::Autostart) {
        todos.push(todo(
            "Remove what starts the payload with Windows",
            &[
                "The command for each entry is under it in the report.",
                "Run it in PowerShell.",
            ],
        ));
    }
    if kinds_now.contains(&Kind::Registry) {
        let mut t = todo(
            "Fix your npm settings",
            &["Edit ~/.npmrc and undo each setting the report names."],
        );
        t.paths = paths_of(current, session.home, |k| k == Kind::Registry);
        todos.push(t);
    }
    // From what was found, not what is left: once npm's file is in
    // quarantine npm does not run at all, and it still has to be put back.
    if found.kinds().any(|k| k == Kind::NpmProgram) {
        todos.push(todo(
            "Reinstall Node.js before you run npm again",
            &[
                "npm itself was changed to start the payload.",
                "Install Node.js again, or this version of it in your version manager.",
            ],
        ));
    }
    if found.kinds().any(|k| k == Kind::AppStartup) {
        todos.push(todo(
            "Reinstall the editors and apps the report names",
            &[
                "Each one was changed to start the payload when it opens.",
                "Quit it and install it again from its maker's site before you open it.",
            ],
        ));
    }
    if found.kinds().any(|k| k == Kind::PthFile) {
        todos.push(todo(
            "Remove the Python package that started the payload",
            &[
                "Uninstall it from that Python, or delete and recreate the",
                "environment. The startup file it left is named in the report.",
            ],
        ));
    }
    todos.push(todo(
        "Change your passwords and keys, from a DIFFERENT computer",
        &[
            "GitHub tokens and SSH keys, npm tokens, cloud keys,",
            "anything in a .env file.",
        ],
    ));
    todos.push(if ran_here && what == What::Computer {
        todo(
            "Rebuild this computer from a clean install",
            &["The payload ran here. Quarantine does not make it safe."],
        )
    } else if ran_here {
        todo(
            "Rebuild the computer these files came from",
            &["The payload ran there. Quarantine does not make it safe."],
        )
    } else {
        todo(
            "Decide whether to rebuild this computer",
            &[
                "The payload runs when an infected project is built or",
                "opened in an editor. If that happened, or you are not",
                "sure, rebuild.",
            ],
        )
    });
    todos.push(todo(
        "Clean your repositories on GitHub",
        &["Choose organization or account below."],
    ));
    blank_lines(&mut out, 2);
    out.push(still_yours(todos.len()));
    numbered(&mut out, &todos);
    let left = todos.len();
    // Clear when the fix left nothing behind: the steps above are still
    // owed, but the closing only asks once the last check has none.
    let clear = current.is_empty() && declined == 0;
    (
        out,
        Finished {
            said,
            left,
            listed,
            clear,
        },
    )
}

pub(crate) fn blank_lines(out: &mut Vec<Vec<Span>>, n: usize) {
    out.extend(std::iter::repeat_n(Vec::new(), n));
}

pub(crate) fn numbered(out: &mut Vec<Vec<Span>>, todos: &[Todo]) {
    for (n, todo) in todos.iter().enumerate() {
        out.push(vec![]);
        out.push(vec![]);
        out.push(vec![
            strong(format!("  {}  ", n + 1)),
            strong(todo.title.clone()),
        ]);
        for path in &todo.paths {
            out.push(vec![p(format!("     {path}"))]);
        }
        for how in &todo.how {
            out.push(vec![dim(format!("     {how}"))]);
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::host::{Platform, Probe, Process, Snapshot};
    use std::collections::VecDeque;
    use std::fs;

    const STRONG: &str = "MARKER-ALPHA";
    const IMPLANT: &str = "implant-process-name-x64";

    /// A console that answers from a list and remembers what was said.
    struct Script {
        answers: VecDeque<String>,
        said: String,
        /// Stand in for a person at a terminal.
        interactive: bool,
        /// Whether opening a page works.
        opens: bool,
        /// Every page it was asked to open.
        opened: Vec<String>,
    }

    impl Script {
        fn new(answers: &[&str]) -> Self {
            Self {
                answers: answers.iter().map(|a| (*a).to_string()).collect(),
                said: String::new(),
                interactive: false,
                opens: true,
                opened: Vec::new(),
            }
        }
    }

    impl Console for Script {
        fn say(&mut self, line: &[Span]) {
            self.said.push_str(&text_of(line));
            self.said.push('\n');
        }
        fn ask(&mut self) -> Option<String> {
            self.said.push_str("  > \n");
            self.answers.pop_front()
        }
        fn progress(&mut self, lines: &[Vec<Span>], last: bool) {
            // What a pipe gets: the finished state, once.
            if last {
                for line in lines {
                    self.say(line);
                }
            }
        }
        fn interactive(&self) -> bool {
            self.interactive
        }
        fn open(&mut self, url: &str) -> bool {
            self.opened.push(url.to_string());
            self.opens
        }
    }

    fn ind() -> Indicators {
        Indicators {
            strong: vec![STRONG.into()],
            bad_packages: vec!["evil-campaign-pkg".into()],
            implant_names: vec![IMPLANT.into()],
            ..Indicators::default()
        }
    }

    struct World {
        dir: PathBuf,
        quarantine: PathBuf,
    }

    impl World {
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let dir = std::env::temp_dir().join(format!("prc-guide-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            for sub in ["home", "root", "ioc", "repo"] {
                fs::create_dir_all(dir.join(sub)).expect("mkdir");
            }
            for (file, body) in files {
                let path = dir.join(file);
                fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
                fs::write(path, body).expect("write");
            }
            Self {
                quarantine: dir.join("q"),
                dir,
            }
        }

        fn repo(&self) -> String {
            self.dir.join("repo").display().to_string()
        }

        fn run_with(&self, host: Option<&dyn Host>, answers: &[&str]) -> (Outcome, Script) {
            let ind = ind();
            let session = Session {
                ind: &ind,
                ioc_dir: &self.dir.join("ioc"),
                home: &self.dir.join("home"),
                host,
                quarantine: &self.quarantine,
                report: &self.dir.join("home/polinrider-report.txt"),
                system: "Linux",
                unicode: false,
                forge: &crate::remote::Supplied::new(self.dir.join("forge")),
                evidence: &self.dir.join("evidence"),
                stamp: "20261003T120000Z",
            };
            let mut io = Script::new(answers);
            let outcome = run(&session, &mut io);
            (outcome, io)
        }

        /// As `run`, with a person at the keyboard and an opener that
        /// works or does not.
        fn run_at_terminal(&self, opens: bool, answers: &[&str]) -> (Outcome, Script) {
            let ind = ind();
            let session = Session {
                ind: &ind,
                ioc_dir: &self.dir.join("ioc"),
                home: &self.dir.join("home"),
                host: None,
                quarantine: &self.quarantine,
                report: &self.dir.join("home/polinrider-report.txt"),
                system: "Linux",
                unicode: false,
                forge: &crate::remote::Supplied::new(self.dir.join("forge")),
                evidence: &self.dir.join("evidence"),
                stamp: "20261003T120000Z",
            };
            let mut io = Script::new(answers);
            io.interactive = true;
            io.opens = opens;
            let outcome = run(&session, &mut io);
            (outcome, io)
        }

        fn run(&self, answers: &[&str]) -> (Outcome, Script) {
            self.run_with(None, answers)
        }

        fn config(&self) -> String {
            fs::read_to_string(self.dir.join("repo/postcss.config.mjs")).expect("read")
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn infected() -> String {
        format!(
            "export default {{}}\n{}var x='{STRONG}';\n",
            " ".repeat(280)
        )
    }

    /// An unfinished guided check of `repo`, stopped with its save point
    /// after every file there, which had found something in `src/a.js`.
    fn stopped_guided_check(w: &World) {
        let home = w.dir.join("home");
        let report = home.join("polinrider-report.txt");
        fs::write(
            &report,
            "PolinRider guided check, in progress. The full report replaces this when the session ends.\n",
        )
        .expect("write");
        let repo = PathBuf::from(w.repo());
        let mut p = progress::Run {
            version: crate::cli::version(),
            indicators: progress::indicators_digest(&w.dir.join("ioc")),
            mode: "guide".into(),
            options: vec!["folders".into(), format!("home {}", home.display())],
            roots: vec![repo.clone()],
            report: report.clone(),
        }
        .progress(1_763_143_320);
        p.pid = 0;
        p.save(
            5_000,
            &repo.join("zzz"),
            &[repo.join("src/a.js")],
            1_763_143_400,
        );
        p.write(&progress::path_for(&report)).expect("write");
    }

    #[test]
    fn a_stopped_guided_check_is_continued_on_a_yes_and_reads_only_what_it_must() {
        let w = World::new(
            "resume-yes",
            &[
                ("repo/src/a.js", &infected()),
                ("repo/src/b.js", &infected()),
            ],
        );
        stopped_guided_check(&w);
        let (outcome, io) = w.run(&["folder", &w.repo(), "", "yes", "no", "done"]);
        assert!(
            io.said
                .contains("  An earlier check of these folders did not finish."),
            "{}",
            io.said
        );
        assert!(io.said.contains("  Continue from where it stopped?"));
        assert!(io
            .said
            .contains("  Type yes to carry on from there, and redo the quick checks."));
        assert!(io
            .said
            .contains("  Steps 1 and 3 run again in full. They are quick."));
        // a.js had a finding and is read again; b.js sorts before the save
        // point and had none, so it is not read: the stopped check read it.
        assert!(outcome.report.contains("src/a.js"), "{}", outcome.report);
        assert!(!outcome.report.contains("src/b.js"), "{}", outcome.report);
        assert!(outcome.report.contains("== Resumed =="));
        assert!(!progress::path_for(&w.dir.join("home/polinrider-report.txt")).exists());
    }

    #[test]
    fn a_stopped_guided_check_is_started_again_on_a_no() {
        let w = World::new(
            "resume-no",
            &[
                ("repo/src/a.js", &infected()),
                ("repo/src/b.js", &infected()),
            ],
        );
        stopped_guided_check(&w);
        let (outcome, io) = w.run(&["folder", &w.repo(), "", "maybe", "no", "no", "done"]);
        assert!(
            io.said.contains("  Type yes or no. q quits."),
            "{}",
            io.said
        );
        assert!(!io.said.contains("Continuing the check"));
        assert!(outcome.report.contains("src/a.js"));
        assert!(outcome.report.contains("src/b.js"), "every file is read");
        assert!(!outcome.report.contains("== Resumed =="));
        assert!(!progress::path_for(&w.dir.join("home/polinrider-report.txt")).exists());
    }

    #[test]
    fn quitting_before_a_check_is_not_a_clean_result() {
        let w = World::new("quit", &[]);
        let (outcome, io) = w.run(&["q"]);
        assert_eq!(outcome.exit, ExitCode::CouldNotRun);
        assert!(io.said.contains("Nothing was checked"));
    }

    const ASK: &str = "  All clean. I keep this tool current on my own.\n  If it saved you a bad day, you can buy me a coffee.\n\n  Type yes to open buymeacoffee.com/msingh, or press Enter to exit.\n";

    #[test]
    fn a_clean_session_at_a_terminal_asks_once_for_support_and_yes_opens_the_page() {
        let w = World::new(
            "support-yes",
            &[("repo/postcss.config.mjs", "export default {}\n")],
        );
        let (outcome, io) = w.run_at_terminal(true, &["folder", &w.repo(), "", "done", "yes"]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert!(io.said.contains(ASK), "{}", io.said);
        assert_eq!(io.said.matches("buy me a coffee").count(), 1);
        // It comes after the report is named, as the last thing said.
        let report = io.said.find("The report:").expect("report named");
        assert!(io.said.find(ASK).expect("asked") > report);
        assert_eq!(io.opened, [SUPPORT_URL]);
        assert!(!io.said.contains("in your browser"), "{}", io.said);
    }

    #[test]
    fn enter_or_anything_else_at_the_support_ask_just_exits() {
        for answer in ["", "no", "later"] {
            let w = World::new(
                "support-enter",
                &[("repo/postcss.config.mjs", "export default {}\n")],
            );
            let (outcome, io) = w.run_at_terminal(true, &["folder", &w.repo(), "", "done", answer]);
            assert_eq!(outcome.exit, ExitCode::Clean, "{answer:?}");
            assert!(io.said.contains(ASK), "{}", io.said);
            assert!(io.opened.is_empty(), "{answer:?}");
            assert!(!io.said.contains("in your browser"));
        }
        // Input that ends at the ask is not a yes either, and not a failure.
        let w = World::new(
            "support-eof",
            &[("repo/postcss.config.mjs", "export default {}\n")],
        );
        let (outcome, io) = w.run_at_terminal(true, &["folder", &w.repo(), "", "done"]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert!(io.opened.is_empty());
        assert!(!io.said.contains("Stopped"), "{}", io.said);
    }

    #[test]
    fn when_the_browser_cannot_be_opened_the_address_is_printed() {
        let w = World::new(
            "support-fail",
            &[("repo/postcss.config.mjs", "export default {}\n")],
        );
        let (outcome, io) = w.run_at_terminal(false, &["folder", &w.repo(), "", "done", "yes"]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert_eq!(io.opened, [SUPPORT_URL]);
        assert!(
            io.said
                .contains("  Open https://buymeacoffee.com/msingh in your browser."),
            "{}",
            io.said
        );
    }

    #[test]
    fn nobody_at_a_terminal_is_never_asked_for_support() {
        let w = World::new(
            "support-pipe",
            &[("repo/postcss.config.mjs", "export default {}\n")],
        );
        let (outcome, io) = w.run(&["folder", &w.repo(), "", "done"]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert!(!io.said.contains("coffee"), "{}", io.said);
        assert!(!io.said.contains("buymeacoffee"), "{}", io.said);
        assert!(io.opened.is_empty());
    }

    #[test]
    fn a_session_that_found_something_never_asks_for_support() {
        // Fixed, with steps still the operator's.
        let w = World::new("support-fixed", &[("repo/postcss.config.mjs", &infected())]);
        let (outcome, io) = w.run_at_terminal(true, &["folder", &w.repo(), "", "yes", "", "yes"]);
        assert_ne!(outcome.exit, ExitCode::Clean, "{}", io.said);
        assert!(!io.said.contains("coffee"), "{}", io.said);
        assert!(io.opened.is_empty());
        // Declined, so still infected.
        let w = World::new(
            "support-declined",
            &[("repo/postcss.config.mjs", &infected())],
        );
        let (outcome, io) =
            w.run_at_terminal(true, &["folder", &w.repo(), "", "no", "done", "yes"]);
        assert_eq!(outcome.exit, ExitCode::Confirmed, "{}", io.said);
        assert!(!io.said.contains("coffee"), "{}", io.said);
        assert!(io.opened.is_empty());
        // Stopped before anything was checked.
        let w = World::new("support-quit", &[]);
        let (outcome, io) = w.run_at_terminal(true, &["q", "yes"]);
        assert_eq!(outcome.exit, ExitCode::CouldNotRun);
        assert!(!io.said.contains("coffee"), "{}", io.said);
    }

    #[test]
    fn all_clean_needs_every_check_clear_and_nothing_left() {
        let f = |left, clear| Finished {
            said: p("x"),
            left,
            listed: "x",
            clear,
        };
        let ok = Some(ExitCode::Clean);
        assert!(all_clean(&[f(0, true)], ok));
        assert!(all_clean(
            &[f(5, true), f(0, true)],
            Some(ExitCode::Confirmed)
        ));
        assert!(!all_clean(&[], ok));
        assert!(!all_clean(&[f(0, true)], None));
        assert!(!all_clean(&[f(0, true)], Some(ExitCode::CouldNotRun)));
        assert!(!all_clean(&[f(1, true)], ok));
        assert!(!all_clean(&[f(0, false)], ok));
        assert!(!all_clean(&[f(3, false), f(0, true)], ok));
    }

    #[test]
    fn a_clean_folder_ends_clean_without_asking_to_change_anything() {
        let w = World::new(
            "clean",
            &[("repo/postcss.config.mjs", "export default {}\n")],
        );
        let (outcome, io) = w.run(&["folder", &w.repo(), "", "done"]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert!(io.said.contains("NOTHING FOUND"), "{}", io.said);
        assert!(!io.said.contains("Type yes"), "{}", io.said);
        assert!(io.said.contains("STEP 4 OF 4"));
        assert!(io.said.contains("  Nothing found in this folder."));
        assert!(io
            .said
            .contains("      found      nothing against today's indicators"));
        // Without this computer to offer, GitHub comes next, or done.
        assert!(io.said.contains("  Type organization, account or done."));
        assert!(io
            .said
            .contains("  Finished. Nothing found in this folder."));
        assert!(io.said.contains("  The report: ~/polinrider-report.txt"));
        assert!(io
            .said
            .contains("Indicators change every week. Check again after an update."));
    }

    #[test]
    fn the_summary_is_plain_words_and_names_no_path() {
        // The person reading this is stressed. Counts and what they mean
        // first; the paths are one word away, and in the report.
        let w = World::new(
            "summary",
            &[
                ("repo/postcss.config.mjs", &infected()),
                ("repo/public/fake.woff2", "var a = 1\n"),
                (
                    "repo/package.json",
                    "{\"dependencies\":{\"evil-campaign-pkg\":\"1\"}}\n",
                ),
            ],
        );
        let (_, io) = w.run(&["folder", &w.repo(), ""]);
        let step3 = io.said.split("What I found").nth(1).expect("step 3");
        assert!(step3.contains("Checked 3 files in 1 folder."), "{step3}");
        assert!(step3.contains("CONFIRMED   3"), "{step3}");
        assert!(step3.contains("1 config file with the payload hidden in it"));
        assert!(step3.contains("1 font file that is really a script"));
        assert!(step3.contains("1 project that depends on a campaign package"));
        assert!(step3.contains("I can deal with 2 of the 3 now:"), "{step3}");
        assert!(!step3.contains("postcss.config.mjs"), "{step3}");
        assert!(!step3.contains("[HIT]"), "{step3}");
    }

    #[test]
    fn a_folder_check_shows_its_three_steps_and_each_finding_as_found() {
        let w = World::new(
            "progress",
            &[
                ("repo/postcss.config.mjs", &infected()),
                ("repo/src/index.js", "export const a = 1\n"),
            ],
        );
        let (_, io) = w.run(&["folder", &w.repo(), "", "no", ""]);
        assert!(io.said.contains("STEP 3 OF 4   Checking the folder"));
        assert!(io.said.contains("  This only reads. Nothing is changed."));
        // ADR-0059: what a pipe gets, step by step and as found.
        assert!(
            io.said.contains(
                "  Step 1 of 3  Things that run by themselves\n    CONFIRMED  a build config carries the payload\n               postcss.config.mjs\n    done, 0s\n"
            ),
            "{}",
            io.said
        );
        assert!(io
            .said
            .contains("  Step 2 of 3  Project files\n    done, 0s\n"));
        assert!(io
            .said
            .contains("  Step 3 of 3  Large files against known hashes\n    done, 0s\n"));
        // And the same in the report file, written as it was found.
        assert!(fs::read_to_string(w.dir.join("home/polinrider-report.txt"))
            .expect("report")
            .contains("    CONFIRMED  a build config carries the payload"));
    }

    #[test]
    fn a_scan_goes_through_three_steps_and_hands_over_each_finding_as_made() {
        let w = World::new("stages", &[("repo/postcss.config.mjs", &infected())]);
        let ind = ind();
        let roots = vec![w.dir.join("repo")];
        let scope = Scope {
            roots: &roots,
            ioc_dir: &w.dir.join("ioc"),
            ind: &ind,
            home: None,
            home_read: true,
            git_all: false,
            no_git: false,
            host: None,
            on_infected_config: OnInfectedConfig::Report,
            report: None,
            resume: None,
        };
        let dry = Quarantine::<DryRun>::new(&w.quarantine);
        let mut seen: Vec<String> = Vec::new();
        let v = scan::run_watched(&scope, &mut Sink::Dry(&dry), &mut |event| {
            seen.push(match event {
                scan::Event::Started(n) => format!("start {n}"),
                scan::Event::Done(n, _) => format!("done {n}"),
                scan::Event::Found(f) => format!("found {}", f.what()),
                scan::Event::Count { .. }
                | scan::Event::Repos { .. }
                | scan::Event::Save { .. } => return,
            });
        });
        // The config is a step 1 file, so it is found in step 1, before the
        // project files are read or a single large file hashed.
        assert_eq!(
            seen,
            vec![
                "start 1",
                "found config file contains an indicator",
                "done 1",
                "start 2",
                "done 2",
                "start 3",
                "done 3",
            ]
        );
        assert_eq!(v.times().len(), 3);
    }

    #[test]
    fn details_shows_every_finding_and_then_asks_again() {
        let w = World::new("details", &[("repo/postcss.config.mjs", &infected())]);
        let (_, io) = w.run(&["folder", &w.repo(), "", "details", "no", ""]);
        assert!(io.said.contains("  CONFIRMED\n"), "{}", io.said);
        assert!(io
            .said
            .contains("      config file contains an indicator\n"));
        assert!(io.said.contains("postcss.config.mjs"));
        assert!(io
            .said
            .contains("Type yes to deal with 1 of the 1, or no to leave them."));
        assert_eq!(w.config(), infected(), "details changes nothing");
    }

    #[test]
    fn a_payload_is_stripped_only_after_an_explicit_yes() {
        let w = World::new("yes", &[("repo/postcss.config.mjs", &infected())]);
        let (outcome, io) = w.run(&["folder", &w.repo(), "", "yes", ""]);
        assert_eq!(w.config(), "export default {}\n");
        assert!(w.dir.join("q/manifest.tsv").is_file());
        assert!(io.said.contains("  Done."));
        assert!(io.said.contains("      stripped   "));
        assert!(io
            .said
            .contains("Checked again. No confirmed finding is left"));
        // What was found is still what the session reports.
        assert_eq!(outcome.exit, ExitCode::Confirmed);
        assert!(outcome.report.contains("second check"));
        assert!(outcome.report.contains("Change your passwords and keys"));
    }

    #[test]
    fn a_quarantine_inside_the_checked_folder_is_not_found_again() {
        let mut w = World::new(
            "inside",
            &[
                ("repo/postcss.config.mjs", &infected()),
                ("repo/public/fake.woff2", "var a = 1\n"),
            ],
        );
        w.quarantine = w.dir.join("repo/set-aside");
        let (_, io) = w.run(&["folder", &w.repo(), "", "yes", ""]);
        assert!(w.quarantine.join("manifest.tsv").is_file());
        assert!(io.said.contains("      moved      "));
        assert!(
            io.said.contains("No confirmed finding is left"),
            "{}",
            io.said
        );
    }

    #[test]
    fn no_leaves_everything_exactly_as_it_was_and_says_what_is_left() {
        let w = World::new("no", &[("repo/postcss.config.mjs", &infected())]);
        let (outcome, io) = w.run(&["folder", &w.repo(), "", "no", ""]);
        assert_eq!(w.config(), infected());
        assert!(!w.dir.join("q").exists(), "no quarantine is even created");
        assert!(io.said.contains("Left as it is"));
        assert!(!io.said.contains("  Done."));
        assert!(io
            .said
            .contains("Deal with the 1 finding you left in place"));
        assert_eq!(outcome.exit, ExitCode::Confirmed);
    }

    #[test]
    fn enter_or_anything_that_is_not_yes_never_changes_a_file() {
        // Enter, a typo, "sure", "ok": each asks again. Only yes writes.
        let w = World::new("blank", &[("repo/postcss.config.mjs", &infected())]);
        let (_, io) = w.run(&["folder", &w.repo(), "", "", "sure", "ok", "y e s"]);
        assert_eq!(
            w.config(),
            infected(),
            "input ran out while it was still asking: nothing is changed"
        );
        assert!(io.said.contains("Type yes, no or details"));
        assert!(io.said.contains("Input ended"));
    }

    #[test]
    fn q_at_the_question_stops_without_changing_anything() {
        let w = World::new("q-apply", &[("repo/postcss.config.mjs", &infected())]);
        let (outcome, io) = w.run(&["folder", &w.repo(), "", "q"]);
        assert_eq!(w.config(), infected());
        assert!(io.said.contains("Stopped. Nothing further was changed."));
        assert_eq!(outcome.exit, ExitCode::Confirmed);
    }

    #[test]
    fn answers_are_words_and_a_wrong_one_asks_again() {
        let w = World::new("retry", &[("repo/index.js", "export const a = 1\n")]);
        let (outcome, io) = w.run(&["1", "", "FOLDER", "/definitely/not/here", "", &w.repo(), ""]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert!(io.said.contains("Type folder, organization or account."));
        assert!(io.said.contains("That folder does not exist"));
        assert!(io.said.contains("I need a folder to check"));
        assert!(!io.said.contains("Type 1 or 2"));
    }

    #[test]
    fn back_returns_to_the_first_question() {
        let w = World::new("back", &[("repo/index.js", "export const a = 1\n")]);
        let (outcome, io) = w.run(&["folder", "back", "folder", &w.repo(), ""]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert_eq!(io.said.matches("STEP 1 OF 4").count(), 2);
    }

    #[test]
    fn a_running_implant_is_named_and_no_question_is_put_that_has_no_yes() {
        let w = World::new(
            "computer",
            &[("home/code/index.js", "export const a = 1\n")],
        );
        let mut host = Snapshot::quiet(Platform::Linux, w.dir.join("root"));
        host.processes = Probe::Read(vec![Process {
            pid: 4242,
            name: "implant-process".into(),
            command: "x".into(),
        }]);
        // Enter accepts the whole home folder.
        let (outcome, io) = w.run_with(Some(&host), &["computer", "", ""]);
        assert_eq!(outcome.exit, ExitCode::Confirmed);
        assert!(
            io.said.contains("Your home folder, and everything in it:"),
            "{}",
            io.said
        );
        assert!(io
            .said
            .contains("Checked 1 file in 1 folder, and this computer."));
        assert!(io.said.contains(", and this computer."));
        assert!(io
            .said
            .contains("1 program from the payload running right now"));
        assert!(io
            .said
            .contains("A running program means the payload has run on this computer."));
        assert!(io.said.contains("None of these can be fixed for you."));
        assert!(!io.said.contains("Type yes"));
        assert!(io.said.contains("  1  Disconnect from the network, now"));
        assert!(io
            .said
            .contains("Rebuild this computer from a clean install"));
    }

    #[test]
    fn a_payload_only_in_project_files_does_not_say_the_computer_is_lost() {
        let w = World::new("project-only", &[("repo/postcss.config.mjs", &infected())]);
        let (_, io) = w.run(&["folder", &w.repo(), "", "yes", ""]);
        assert!(io.said.contains("Nothing here shows that it has run."));
        assert!(io.said.contains("The payload was in your project files."));
        assert!(io.said.contains("Decide whether to rebuild this computer"));
        assert!(!io.said.contains("not safe yet"));
    }

    #[test]
    fn review_only_lists_what_to_look_at() {
        let w = World::new(
            "review",
            &[(
                "repo/.vscode/tasks.json",
                "{\"tasks\":[{\"runOptions\":{\"runOn\":\"folderOpen\"}}]}\n",
            )],
        );
        let (outcome, io) = w.run(&["folder", &w.repo(), ""]);
        assert_eq!(outcome.exit, ExitCode::Review);
        assert!(io.said.contains("CONFIRMED   0"));
        assert!(io.said.contains("TO REVIEW   1"));
        assert!(io.said.contains("  TO REVIEW\n"));
        assert!(io
            .said
            .contains("Nothing is confirmed. 1 thing needs your eyes."));
        assert!(!io.said.contains("Rebuild"));
    }

    #[test]
    fn computer_checks_the_whole_home_folder_and_folder_suggests_where_code_lives() {
        // The two choices used to be the same check: computer looked in the
        // code folders and so did folder. A payload in ~/Downloads was in
        // neither.
        let w = World::new(
            "home",
            &[
                ("home/code/index.js", "export const a = 1\n"),
                ("home/Downloads/unzipped/postcss.config.mjs", &infected()),
            ],
        );
        let host = Snapshot::quiet(Platform::Linux, w.dir.join("root"));
        let (outcome, io) = w.run_with(Some(&host), &["computer", ""]);
        assert_eq!(outcome.exit, ExitCode::Confirmed, "{}", io.said);
        assert!(io
            .said
            .contains("1 config file with the payload hidden in it"));

        // folder offers the code folder it found, and Enter takes it. The
        // payload in Downloads is outside what was asked for.
        let (outcome, io) = w.run(&["folder", ""]);
        assert!(io
            .said
            .contains("I found these code folders in your home folder:"));
        assert!(io.said.contains("      ~/code\n"), "{}", io.said);
        assert_eq!(outcome.exit, ExitCode::Clean, "{}", io.said);
    }

    #[test]
    fn this_computer_is_not_offered_when_the_host_cannot_be_read() {
        let w = World::new("nohost", &[("repo/index.js", "export const a = 1\n")]);
        let (outcome, io) = w.run(&["computer", "folder", &w.repo(), ""]);
        assert_eq!(outcome.exit, ExitCode::Clean);
        assert!(io
            .said
            .contains("Not available in this build on this system."));
        assert!(io
            .said
            .contains("That is not available here. Type one of the others."));
    }

    #[test]
    fn numbers_and_paths_read_the_way_people_say_them() {
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(48210), "48,210");
        assert_eq!(thousands(1_000_000), "1,000,000");
        let home = Path::new("/home/x");
        assert_eq!(tilde(Path::new("/home/x/Sites/shop"), home), "~/Sites/shop");
        assert_eq!(tilde(Path::new("/home/x"), home), "~");
        assert_eq!(tilde(Path::new("/srv/code"), home), "/srv/code");
        // A path is cleaned on its way to the screen.
        assert_eq!(tilde(Path::new("/srv/a\x1b[2Jb"), home), "/srv/a[2Jb");
    }
}
