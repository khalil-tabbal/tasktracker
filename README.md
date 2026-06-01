# Task Tracker CLI

Task tracker implement of [Roadmap.sh](https://roadmap.sh/projects/task-tracker).

A simple command-line interface to track your tasks — what needs to be done, what's in progress, and what's finished. Tasks are stored locally in a `tasks.json` file.

Built in Rust using only the standard library (no external dependencies).

## Installation

```bash
git clone https://github.com/khalil-tabbal/tasktracker
cd tasktracker
cargo build --release
```

The binary will be at `./target/release/tasktracker`. You can copy it to a directory on your `PATH` to use it as `task-cli`:

```bash
cp ./target/release/tasktracker ~/.local/bin/task-cli
```

## Usage

```text
task-cli <command> [arguments]
```

### Add a task

```bash
task-cli add Buy groceries
task-cli add "Buy groceries and cook dinner"
# Output: Task added successfully (ID: 1)
```

### Update a task

```bash
task-cli update 1 Buy groceries and cook dinner
# Output: Task 1 updated successfully
```

### Delete a task

```bash
task-cli delete 1
# Output: Task 1 deleted successfully
```

### Mark a task as in progress

```bash
task-cli mark-in-progress 1
# Output: Task 1 marked as in-progress
```

### Mark a task as done

```bash
task-cli mark-done 1
# Output: Task 1 marked as done
```

### List tasks

```bash
# All tasks
task-cli list

# Only tasks not yet started
task-cli list todo

# Only tasks in progress
task-cli list in-progress

# Only completed tasks
task-cli list done
```

## Task properties

Each task in `tasks.json` has the following fields:

| Field         | Description                             |
|---------------|-----------------------------------------|
| `id`          | Unique identifier, auto-incremented     |
| `description` | Text description of the task            |
| `status`      | `todo`, `in-progress`, or `done`        |
| `createdAt`   | ISO 8601 timestamp of creation          |
| `updatedAt`   | ISO 8601 timestamp of last update       |

Example `tasks.json`:

```json
[
  {
    "id": 1,
    "description": "Buy groceries and cook dinner",
    "status": "in-progress",
    "createdAt": "2026-06-01T10:00:00Z",
    "updatedAt": "2026-06-01T11:30:00Z"
  },
  {
    "id": 2,
    "description": "Walk the dog",
    "status": "done",
    "createdAt": "2026-06-01T09:00:00Z",
    "updatedAt": "2026-06-01T09:45:00Z"
  }
]
```

## Notes

- `tasks.json` is created automatically in the current directory on the first `add` command.
- Descriptions with spaces do not need quotes — all words after the command are joined.
- Errors (task not found, invalid ID, missing arguments) print to stderr and exit with a non-zero code.

## License

Copyright (c) Khalil Tabbal <khalil.tabbal@gmail.com>

This project is licensed under the MIT license ([LICENSE] or <http://opensource.org/licenses/MIT>)

[LICENSE]: ./LICENSE
