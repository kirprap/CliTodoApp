use std::fs;

#[derive(Debug)]
struct Tasks {
    todo: Vec<String>,
    in_progress: Vec<String>,
    done: Vec<String>,
}

fn get_content() -> String {
    let content = fs::read_to_string("data.txt").unwrap_or_else(|_| {
        let default_content = "TODO:\nIN_PROGRESS:\nDONE:\n";
        fs::write("data.txt", default_content).expect("Failed to write to file");
        default_content.to_string()
    });

    if content.is_empty() {
        let default_content = "TODO:\nIN_PROGRESS:\nDONE:\n";
        fs::write("data.txt", default_content).expect("Failed to write to file");
        return default_content.to_string();
    }

    content
}

fn get_substrings_between_markers(
    content: &str,
    start_marker: &str,
    end_marker: &str,
) -> Vec<String> {
    let mut substrings = Vec::new();
    let mut start = 0;

    while let Some(start_index) = content[start..].find(start_marker) {
        let start_index = start + start_index + start_marker.len();
        let end_index = if end_marker.is_empty() {
            content.len()
        } else if let Some(end_index) = content[start_index..].find(end_marker) {
            start_index + end_index
        } else {
            content.len()
        };

        let subs = content[start_index..end_index].trim();
        if !subs.is_empty() {
            substrings.extend(subs.lines().map(|s| s.trim().to_string()));
        }
        
        
        if end_marker.is_empty() || content[start_index..].find(end_marker).is_none() {
            break;
        }
        
        start = end_index;
    }

    substrings
}

fn parse_tasks() -> Tasks {
    let content = get_content();
    let todo = get_substrings_between_markers(&content, "TODO:", "IN_PROGRESS:");
    let in_progress = get_substrings_between_markers(&content, "IN_PROGRESS:", "DONE:");
    let done = get_substrings_between_markers(&content, "DONE:", "");

    Tasks {
        todo,
        in_progress,
        done,
    }
}


fn main() {
    let mut tasks = parse_tasks();
    let mut running = true;
    while running {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");
       let res = input.trim().to_lowercase();
       match res.as_str(){
        "exit" => {
            fs::write(
                "data.txt",
                format!("TODO:\n{}\nIN_PROGRESS:\n{}\nDONE:\n{}\n",
                    tasks.todo.join("\n"),
                    tasks.in_progress.join("\n"),
                    tasks.done.join("\n"),)
                ).expect("Failed to write to file");
            running = false;
            break;
        },
        "show" => println!("{:#?}", tasks),
        "add" => {
            let mut task = String::new();
            println!("Enter task description:"
        );
            std::io::stdin().read_line(&mut task).expect("Failed to read line");
            tasks.todo.push(task.trim().to_string());
        }
        "update" => {
            let mut task = String::new();
            println!("Enter task description to update:");
            std::io::stdin().read_line(&mut task).expect("Failed to read line");
            let task = task.trim();
            if let Some(pos) = tasks.todo.iter().position(|x| x == task) {
                tasks.todo.remove(pos);
                tasks.in_progress.push(task.to_string());
            } else if let Some(pos) = tasks.in_progress.iter().position(|x| x == task) {
                tasks.in_progress.remove(pos);
                tasks.done.push(task.to_string());
            } else {
                println!("Task not found in TODO or IN_PROGRESS");
            }
        }
        "delete" => {
            let mut task = String::new();
            println!("Enter task description to delete:");
            std::io::stdin().read_line(&mut task).expect("Failed to read line");
            let task = task.trim();
            if let Some(pos) = tasks.todo.iter().position(|x| x == task) {
                tasks.todo.remove(pos);
            } else if let Some(pos) = tasks.in_progress.iter().position(|x| x == task) {
                tasks.in_progress.remove(pos);
            } else if let Some(pos) = tasks.done.iter().position(|x| x == task) {
                tasks.done.remove(pos);
            } else {
                println!("Task not found");
            }
        }
        _ => println!("Unknown command"),
       }
    }
}
