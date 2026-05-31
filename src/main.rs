use clap::{Parser, Subcommand};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Parser)]
#[command(name = "tasktracker", version, about = "A simple task tracking application")]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new task
    Add {
        /// Task description
        description: String,
    },
    Edit {
        /// Task ID
        id: u32,
        /// New task description
        description: String,
    },
    Delete {
        /// Task ID
        id: u32,
    },
    MarkInProgress {
        /// Task ID
        id: u32,
    },
    MarkDone {
        /// Task ID
        id: u32,
    },
    List {
        /// Filter tasks by status (todo, in-progress, done)
        #[arg(short, long)]
        status: Option<String>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Task {
    id: u32,
    description: String,
    status: String,
    created_at: String,
    updated_at: String,
}

const TASKS_FILE: &str = "tasks.json";

fn load_tasks() -> Vec<Task> {
    match fs::read_to_string(TASKS_FILE) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn save_tasks(tasks: &[Task]) {
    let content = serde_json::to_string_pretty(tasks).unwrap();
    fs::write(TASKS_FILE, content).unwrap();
}

fn main() {
    let args = Args::parse();

    match args.command {
        Commands::List {
            status,
        } => {
            let tasks = load_tasks();
            let filtered_tasks: Vec<&Task> = if let Some(s) = status {
                tasks.iter().filter(|t| t.status == s).collect()
            } else {
                tasks.iter().collect()
            };
            for task in filtered_tasks {
                println!("#{} [{}] - {} (created at {}, updated at {})",
                    task.id, task.status, task.description, task.created_at, task.updated_at);
            }
        }
        Commands::Add { description } => {
            let mut tasks = load_tasks();
            let id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let now = Utc::now().to_rfc3339();
            let task = Task {
                id,
                description: description.clone(),
                status: "todo".to_string(),
                created_at: now.clone(),
                updated_at: now,
            };
            tasks.push(task);
            save_tasks(&tasks);
            println!("Tâche #{} créée : {}", id, description);
        }

        Commands::Edit { id, description } => {
            let mut tasks = load_tasks();
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                task.description = description.clone();
                task.updated_at = Utc::now().to_rfc3339();
                save_tasks(&tasks);
                println!("Tâche #{} mise à jour : {}", id, description);
            } else {
                println!("Tâche #{} non trouvée", id);
            }
        }

        Commands::Delete { id } => {
            let mut tasks = load_tasks();
            if let Some(pos) = tasks.iter().position(|t| t.id == id) {
                tasks.remove(pos);
                save_tasks(&tasks);
                println!("Tâche #{} supprimée", id);
            } else {
                println!("Tâche #{} non trouvée", id);
            }
        }
        Commands::MarkInProgress { id } => {
            let mut tasks = load_tasks();
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                task.status = "in-progress".to_string();
                task.updated_at = Utc::now().to_rfc3339();
                save_tasks(&tasks);
                println!("Tâche #{} marquée comme en cours", id);
            } else {
                println!("Tâche #{} non trouvée", id);
            }
        }
        
        Commands::MarkDone { id } => {
            let mut tasks = load_tasks();
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                task.status = "done".to_string();
                task.updated_at = Utc::now().to_rfc3339();
                save_tasks(&tasks);
                println!("Tâche #{} marquée comme terminée", id);
            } else {
                println!("Tâche #{} non trouvée", id);
            }
        }
    }
}
