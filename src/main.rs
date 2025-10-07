use std::io;

struct Task {
    name: String,
    completed: bool,
}

fn main() {
    let mut tasks: Vec<Task> = Vec::new();

    loop {
        println!("\n🦀 RUST TASK MANAGER 🦀");
        println!("1️⃣  Add Task");
        println!("2️⃣  View Tasks");
        println!("3️⃣  Complete Task");
        println!("4️⃣  Exit");
        println!("Choose an option: ");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => add_task(&mut tasks),
            "2" => view_tasks(&tasks),
            "3" => complete_task(&mut tasks),
            "4" => {
                println!("👋 Exiting... Goodbye!");
                break;
            }
            _ => println!("⚠️  Invalid option, please try again!"),
        }
    }
}

fn add_task(tasks: &mut Vec<Task>) {
    let mut name = String::new();
    println!("Enter task name:");
    io::stdin().read_line(&mut name).unwrap();

    let task = Task {
        name: name.trim().to_string(),
        completed: false,
    };

    tasks.push(task);
    println!("✅ Task added successfully!");
}

fn view_tasks(tasks: &Vec<Task>) {
    println!("\n📝 TASK LIST:");
    if tasks.is_empty() {
        println!("(No tasks yet)");
        return;
    }

    for (i, task) in tasks.iter().enumerate() {
        let status = if task.completed { "✅ Done" } else { "🕐 Pending" };
        println!("{}. {} - {}", i + 1, task.name, status);
    }
}

fn complete_task(tasks: &mut Vec<Task>) {
    if tasks.is_empty() {
        println!("No tasks to complete!");
        return;
    }

    view_tasks(tasks);
    println!("Enter the task number to complete:");

    let mut index = String::new();
    io::stdin().read_line(&mut index).unwrap();

    match index.trim().parse::<usize>() {
        Ok(num) if num > 0 && num <= tasks.len() => {
            tasks[num - 1].completed = true;
            println!("🎉 Task marked as completed!");
        }
        _ => println!("⚠️ Invalid task number!"),
    }
}
