use std::io;
use std::io::Read;

fn project() {
    let mut file = std::fs::File::open("project.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    
    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }
}

fn employee() {
    let mut file = std::fs::File::open("staff_tb.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    
    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }
}

fn customer() {
    let mut file = std::fs::File::open("customer.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    
    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }
}

fn vendor() {
    let mut file = std::fs::File::open("dataplan.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    
    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }
}

fn admin() {
    let mut file = std::fs::File::open("project.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }

    let mut file = std::fs::File::open("staff_tb.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();

    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }

    let mut file = std::fs::File::open("customer.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    
    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }

    let mut file = std::fs::File::open("dataplan.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    
    for line in contents.lines() {
        if !line.starts_with("--") && !line.starts_with("SET ") && !line.is_empty() {
            println!("{}", line);}
    }
}


fn main(){

    println!("Welcome to the Globacom Ltd Database app");
    println!("\nFirstly, we need to identify your level in the company");
    println!("Enter '1' if you are an administrator");
    println!("Enter '2' if you are a project manager");
    println!("Enter '3' if you are an employee");
    println!("Enter '4' if you are a customer");
    println!("Enter '5' if you are a vendor");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let level:u32 = input.trim().parse().expect("Invalid input");

    if level == 1 {
        println!("Great!, you are an administrator");
        admin();
    }

    else if level == 2 {
        println!("Great!, you are a project manager");
        project();
    }

    else if level == 3 {
        println!("Great!, you are an employee");
        employee();
    }

    else if level == 4 {
        println!("Great!, you are a customer");
        customer();
    }

    else if level == 5 {
        println!("Great!, you are a vendor");
        vendor();
    }

    else {
        println!("You have entered an invalid input");
    }
}