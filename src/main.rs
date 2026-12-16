//! this is a pomodoro timer for intense work
//! no relaxed lofi
//!
//! to install:
//! cargo install intense-pomodor
//!
//! to run:
//! intense-pomodor

use rodio::Decoder;
use std::path::PathBuf;

use std::fs::OpenOptions;
use std::io::{Cursor, Write};
use std::sync::mpsc::channel;
use time::OffsetDateTime; // Make sure to bring in format_description

use std::time::Duration;
use std::time::SystemTime;

static SCREAM_MP3: &[u8] = include_bytes!("../scream.mp3");

static BELL_MP3: &[u8] = include_bytes!("../bell.mp3");

// make fsa
enum States {
    working,    // get into and start clock
    break_time, // get info and start break
}

enum Action {
    goto_working,
    goto_break,
}

struct Window {
    state: States,
}

impl Window {
    fn new() -> Window {
        Window {
            state: States::working,
        }
    }
    // working can go to working for break
    // break can only go to working
    fn chang_state(&mut self, action: Action) {
        match (&self.state, action) {
            (States::working, Action::goto_working) => {
                self.state = States::working;
            }
            (States::working, Action::goto_break) => {
                self.state = States::break_time;
            }
            (States::break_time, _) => self.state = States::working,
        }
    }
    fn run(&mut self) {
        loop {
            let action = match &self.state {
                States::working => self.work_handeler(),
                States::break_time => self.break_handler(),
            };
            self.chang_state(action);
        }
    }
    fn work_handeler(&mut self) -> Action {
        spaceing();
        println!("use this command to record your work  ");
        println!("asciinema record 7-9_6pm.cast ");
        let task = get_input("what are you going to work on");

        write("task", &task);

        println!("how may minutes do you want to work");
        let mut minutes = String::new();
        match std::io::stdin().read_line(&mut minutes) {
            Ok(_) => {}
            Err(e) => {
                println!("error: {e}")
            }
        }

        let seconds = minutes
            .trim()
            .parse::<i32>()
            .expect("that was not a valid u64 number")
            * 60;

        let start = SystemTime::now();
        let start_str = format!("{:?}", start);
        let now_local: OffsetDateTime = OffsetDateTime::now_utc();
        write("start-time", &now_local.to_string());
        let (tx, rx) = channel::<()>();
        let join_handel = std::thread::spawn(move || {
            let mut input = String::new();
            // This blocks the background thread until the user presses Enter
            let _ = std::io::stdin().read_line(&mut input);
            // Send a signal back to the main thread
            let _ = tx.send(());
        });

        let mut duration: i32 = 0;

        loop {
            print!("{}[2J{}[1;1H", 27 as char, 27 as char);

            let now = SystemTime::now();
            duration = now
                .duration_since(start)
                .expect("error getting duration_since")
                .as_secs()
                .try_into()
                .unwrap();

            let seconds_left = seconds - duration;
            let display_minutes = seconds_left / 60;
            let display_seconds = seconds_left % 60;
            // print!("minutes: ");
            // print_color(&to_binary_str(display_minutes));
            // print!(", seconds: ");
            // print_color(&to_binary_str(display_seconds));
            // println!("");
            //
            println!(
                "minutes: {}, seconds: {}",
                to_binary_str(display_minutes),
                to_binary_str(display_seconds)
            );
            println!();
            match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(_) => {
                    println!("worked for: {display_minutes}:{display_seconds}");
                    break;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // Just timed out, continue standard loop execution
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    // The input thread disconnected/panicked, break
                    println!("worked for: {display_minutes}:{display_seconds}");
                    break;
                }
            }
            if seconds_left == 0 {
                let handle = rodio::DeviceSinkBuilder::open_default_sink()
                    .expect("open default audio stream");
                let player = rodio::Player::connect_new(&handle.mixer());
                // Load a sound from a file, using a path relative to Cargo.toml }
                let file = Cursor::new(BELL_MP3);
                let source = Decoder::try_from(file).unwrap();
                // Play the sound directly on the device
                handle.mixer().add(source);
                // does not work
                // Command::new("wall").args(["Work time done"]);

                // The sound plays in a separate audio thread,
                // so we need to keep the main thread hile it's playing.
                std::thread::sleep(std::time::Duration::from_secs(3));

                println!("worked for: {display_minutes}:{display_seconds}");
            }
            if seconds_left % 60 * 5 == 0 && seconds_left != 0 {
                let mut handle = rodio::DeviceSinkBuilder::open_default_sink()
                    .expect("open default audio stream");
                let file = Cursor::new(SCREAM_MP3);
                let source = Decoder::try_from(file).unwrap();
                handle.log_on_drop(false);
                handle.mixer().add(source);
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
        }
        // rx
        let now_local: OffsetDateTime = OffsetDateTime::now_utc();
        // let s = format!("end: {}", now_local);
        write("end", &now_local.to_string());

        let learn = get_input("what did you learn");

        write("learned", &learn);
        let is_continue = get_input("another work session? N to stop, any key to continue");
        print!("{}", is_continue);
        if is_continue.trim() == "N" {
            println!("stopping");
            return Action::goto_break;
        }

        Action::goto_working
    }
    fn break_handler(&mut self) -> Action {
        //TODO: make a timer method and reuse method in work and break so break can have a timer
        println!("wait as log as you need, then you can start a new work session below");
        Action::goto_break
    }
}

fn main() {
    println!("{}", read_learnd());
    println!("\x1B[41mGet Ready for some INTENSE work!\x1B[0m");
    let mut app = Window::new();
    app.run();
}

fn get_input(msg: &str) -> String {
    println!("{msg}");
    let mut input = String::new();
    match std::io::stdin().read_line(&mut input) {
        Ok(_) => input,
        Err(e) => {
            println!("error getting input: {e}");
            get_input(msg)
        }
    }
}

fn write(meta_str: &str, text: &str) {
    let text = text.trim();
    let text = format!("{}: {}\n", meta_str, text);

    let path = get_learned_file_path().unwrap();
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();

    file.write_all(text.as_bytes()).unwrap();
    file.flush().unwrap();
}

fn read_learnd() -> String {
    let learnd_path = get_learned_file_path().unwrap();
    let edited = std::fs::read(&learnd_path)
        .map_err(|e| format!("Failed to read edited file: {e}"))
        .unwrap();
    // let s = String { vec: edited };
    let whole_file = String::from_utf8_lossy_owned(edited);
    // let s: Vec<String> = whole_file.split("\n").collect();

    String::from("hi")
}

fn get_learned_file_path() -> Option<PathBuf> {
    // Uses standard OS data dirs (e.g., ~/.local/share/your-crate-name/learned.txt on Linux)
    let mut path = directories::ProjectDirs::from("com", "MaxGaspersScott", "intense-pomodor")?
        .data_dir()
        .to_path_buf();

    std::fs::create_dir_all(&path).ok()?;
    path.push("learned.txt");
    Some(path)
}

fn spaceing() {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("learned.txt")
        .unwrap();

    file.write_all("\n\n".as_bytes()).unwrap();
    file.flush().unwrap();
}

fn to_binary_str(mut num: i32) -> String {
    let mut displayibl = if num >= 0 {
        format!("{:0>9b}", num)
    } else {
        num *= -1;
        format!("-{:0>9b}", num)
    };

    displayibl.insert_str(3, "-");
    displayibl.insert_str(7, "-");
    displayibl
}

fn print_color(input: &str) {
    let mut is_odd = false;
    for ch in input.chars() {
        if ch.eq(&'-') {
            print!("-");
            continue;
        }
        if is_odd {
            print!("{ch}");
        } else {
            print!("\x1B[21m{ch}\x1B[0m")
        }
        is_odd = !is_odd;
    }
}
