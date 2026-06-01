use std::env;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

const TASKS_FILE: &str = "tasks.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Todo,
    InProgress,
    Done,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::InProgress => "in-progress",
            Status::Done => "done",
        }
    }

    fn from_str(s: &str) -> Option<Self> {
        match s {
            "todo" => Some(Status::Todo),
            "in-progress" => Some(Status::InProgress),
            "done" => Some(Status::Done),
            _ => None,
        }
    }
}

struct Task {
    id: u32,
    description: String,
    status: Status,
    created_at: String,
    updated_at: String,
}

// ── Timestamp ────────────────────────────────────────────────────────────────

fn now_iso8601() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    secs_to_iso8601(secs)
}

fn is_leap(y: u32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn secs_to_iso8601(secs: u64) -> String {
    let mut rem = secs;
    let s = rem % 60;
    rem /= 60;
    let min = rem % 60;
    rem /= 60;
    let h = rem % 24;
    rem /= 24;

    let mut year = 1970u32;
    loop {
        let dy: u64 = if is_leap(year) { 366 } else { 365 };
        if rem < dy {
            break;
        }
        rem -= dy;
        year += 1;
    }

    let dpm: [u64; 12] = [
        31,
        if is_leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut month = 1u32;
    for &dim in &dpm {
        if rem < dim {
            break;
        }
        rem -= dim;
        month += 1;
    }
    let day = rem + 1;

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, h, min, s
    )
}

// ── JSON serializer ───────────────────────────────────────────────────────────

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn tasks_to_json(tasks: &[Task]) -> String {
    if tasks.is_empty() {
        return "[]\n".to_string();
    }
    let mut out = String::from("[\n");
    for (i, t) in tasks.iter().enumerate() {
        out.push_str(&format!(
            "  {{\n    \"id\": {},\n    \"description\": \"{}\",\n    \"status\": \"{}\",\n    \"createdAt\": \"{}\",\n    \"updatedAt\": \"{}\"\n  }}",
            t.id,
            json_escape(&t.description),
            t.status.as_str(),
            t.created_at,
            t.updated_at,
        ));
        if i + 1 < tasks.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("]\n");
    out
}

// ── JSON parser ───────────────────────────────────────────────────────────────

fn skip_ws(b: &[u8], pos: &mut usize) {
    while *pos < b.len() && matches!(b[*pos], b' ' | b'\t' | b'\n' | b'\r') {
        *pos += 1;
    }
}

fn parse_string(b: &[u8], pos: &mut usize) -> Option<String> {
    if b.get(*pos) != Some(&b'"') {
        return None;
    }
    *pos += 1;
    let mut s = String::new();
    while *pos < b.len() {
        match b[*pos] {
            b'"' => {
                *pos += 1;
                return Some(s);
            }
            b'\\' => {
                *pos += 1;
                if *pos < b.len() {
                    s.push(match b[*pos] {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        c => c as char,
                    });
                    *pos += 1;
                }
            }
            c => {
                s.push(c as char);
                *pos += 1;
            }
        }
    }
    None
}

fn skip_value(b: &[u8], pos: &mut usize) {
    skip_ws(b, pos);
    match b.get(*pos) {
        Some(&b'"') => {
            parse_string(b, pos);
        }
        Some(&b'{') => {
            *pos += 1;
            loop {
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(&b'}') | None => {
                        *pos += 1;
                        break;
                    }
                    Some(&b',') => {
                        *pos += 1;
                    }
                    Some(&b'"') => {
                        parse_string(b, pos);
                        skip_ws(b, pos);
                        if b.get(*pos) == Some(&b':') {
                            *pos += 1;
                        }
                        skip_value(b, pos);
                    }
                    _ => {
                        *pos += 1;
                    }
                }
            }
        }
        Some(&b'[') => {
            *pos += 1;
            loop {
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(&b']') | None => {
                        *pos += 1;
                        break;
                    }
                    Some(&b',') => {
                        *pos += 1;
                    }
                    _ => {
                        skip_value(b, pos);
                    }
                }
            }
        }
        _ => {
            while *pos < b.len()
                && !matches!(b[*pos], b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r')
            {
                *pos += 1;
            }
        }
    }
}

fn parse_task_object(b: &[u8], pos: &mut usize) -> Option<Task> {
    let mut id = 0u32;
    let mut description = String::new();
    let mut status = Status::Todo;
    let mut created_at = String::new();
    let mut updated_at = String::new();

    loop {
        skip_ws(b, pos);
        match b.get(*pos) {
            Some(&b'}') | None => {
                *pos += 1;
                break;
            }
            Some(&b',') => {
                *pos += 1;
                continue;
            }
            Some(&b'"') => {
                let key = parse_string(b, pos)?;
                skip_ws(b, pos);
                if b.get(*pos) != Some(&b':') {
                    return None;
                }
                *pos += 1;
                skip_ws(b, pos);
                match key.as_str() {
                    "id" => {
                        let start = *pos;
                        while *pos < b.len() && b[*pos].is_ascii_digit() {
                            *pos += 1;
                        }
                        id = std::str::from_utf8(&b[start..*pos]).ok()?.parse().ok()?;
                    }
                    "description" => {
                        description = parse_string(b, pos)?;
                    }
                    "status" => {
                        status = Status::from_str(&parse_string(b, pos)?).unwrap_or(Status::Todo);
                    }
                    "createdAt" => {
                        created_at = parse_string(b, pos)?;
                    }
                    "updatedAt" => {
                        updated_at = parse_string(b, pos)?;
                    }
                    _ => {
                        skip_value(b, pos);
                    }
                }
            }
            _ => {
                *pos += 1;
            }
        }
    }

    if id == 0 {
        return None;
    }
    Some(Task {
        id,
        description,
        status,
        created_at,
        updated_at,
    })
}

fn parse_tasks(input: &str) -> Vec<Task> {
    let b = input.as_bytes();
    let mut pos = 0;
    let mut tasks = Vec::new();

    skip_ws(b, &mut pos);
    if b.get(pos) != Some(&b'[') {
        return tasks;
    }
    pos += 1;

    loop {
        skip_ws(b, &mut pos);
        match b.get(pos) {
            Some(&b']') | None => break,
            Some(&b',') => {
                pos += 1;
            }
            Some(&b'{') => {
                pos += 1;
                if let Some(t) = parse_task_object(b, &mut pos) {
                    tasks.push(t);
                }
            }
            _ => {
                pos += 1;
            }
        }
    }

    tasks
}

// ── File I/O ──────────────────────────────────────────────────────────────────

fn load_tasks() -> Vec<Task> {
    match fs::read_to_string(TASKS_FILE) {
        Ok(content) => parse_tasks(&content),
        Err(_) => Vec::new(),
    }
}

fn save_tasks(tasks: &[Task]) {
    if let Err(e) = fs::write(TASKS_FILE, tasks_to_json(tasks)) {
        eprintln!("Error saving tasks: {}", e);
        std::process::exit(1);
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn parse_id(s: &str) -> u32 {
    s.parse().unwrap_or_else(|_| {
        eprintln!("Error: '{}' is not a valid task ID", s);
        std::process::exit(1);
    })
}

fn require_args(args: &[String], n: usize, usage: &str) {
    if args.len() < n {
        eprintln!("Usage: {}", usage);
        std::process::exit(1);
    }
}

fn mark_status(args: &[String], new_status: &str) {
    require_args(args, 3, &format!("task-cli {} <id>", args[1]));
    let id = parse_id(&args[2]);
    let mut tasks = load_tasks();
    match tasks.iter_mut().find(|t| t.id == id) {
        Some(task) => {
            task.status = Status::from_str(new_status).unwrap_or(Status::Todo);
            task.updated_at = now_iso8601();
            save_tasks(&tasks);
            println!("Task {} marked as {}", id, new_status);
        }
        None => {
            eprintln!("Error: task {} not found", id);
            std::process::exit(1);
        }
    }
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: task-cli <command> [args]");
        eprintln!("Commands: add, update, delete, mark-in-progress, mark-done, list");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "add" => {
            require_args(&args, 3, "task-cli add <description>");
            let mut tasks = load_tasks();
            let id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let now = now_iso8601();
            tasks.push(Task {
                id,
                description: args[2..].join(" "),
                status: Status::Todo,
                created_at: now.clone(),
                updated_at: now,
            });
            save_tasks(&tasks);
            println!("Task added successfully (ID: {})", id);
        }

        "update" => {
            require_args(&args, 4, "task-cli update <id> <description>");
            let id = parse_id(&args[2]);
            let mut tasks = load_tasks();
            match tasks.iter_mut().find(|t| t.id == id) {
                Some(task) => {
                    task.description = args[3..].join(" ");
                    task.updated_at = now_iso8601();
                    save_tasks(&tasks);
                    println!("Task {} updated successfully", id);
                }
                None => {
                    eprintln!("Error: task {} not found", id);
                    std::process::exit(1);
                }
            }
        }

        "delete" => {
            require_args(&args, 3, "task-cli delete <id>");
            let id = parse_id(&args[2]);
            let mut tasks = load_tasks();
            match tasks.iter().position(|t| t.id == id) {
                Some(pos) => {
                    tasks.remove(pos);
                    save_tasks(&tasks);
                    println!("Task {} deleted successfully", id);
                }
                None => {
                    eprintln!("Error: task {} not found", id);
                    std::process::exit(1);
                }
            }
        }

        "mark-in-progress" => mark_status(&args, "in-progress"),
        "mark-done" => mark_status(&args, "done"),

        "list" => {
            let tasks = load_tasks();
            let filter = args.get(2).map(|s| s.as_str());
            let mut found = false;
            for task in &tasks {
                if filter.is_none() || filter == Some(task.status.as_str()) {
                    println!(
                        "[{}] #{} - {} (created: {}, updated: {})",
                        task.status.as_str(),
                        task.id,
                        task.description,
                        task.created_at,
                        task.updated_at
                    );
                    found = true;
                }
            }
            if !found {
                match filter {
                    Some(f) => println!("No tasks with status '{}'", f),
                    None => println!("No tasks found"),
                }
            }
        }

        cmd => {
            eprintln!("Unknown command: '{}'", cmd);
            eprintln!("Commands: add, update, delete, mark-in-progress, mark-done, list");
            std::process::exit(1);
        }
    }
}
