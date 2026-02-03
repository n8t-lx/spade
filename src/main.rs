use std::io::{Write, self};
use std::process::Command;

fn main() {
    
    loop {
        let last_status = 0;

        let starship_output = Command::new("starship")
    .arg("prompt")
    .arg(format!("--status={}", last_status))
    .output()
    .ok();

        // thanks random reddit and stack overflow posts for the cd 
        // and starship help :3
        
        if let Some(output) = starship_output {
    let raw_prompt = String::from_utf8_lossy(&output.stdout);
    
    let clean_prompt = raw_prompt.replace("\\[", "").replace("\\]", "");
    
    print!("{}", clean_prompt);
}
        else {
            let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("unknown"));
            print!("\x1b[36m {} \n \x1b[34m 0_0 > \x1b[0m", cwd.display());
        }

        io::stdout().flush().unwrap();

    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("failed to read line");

    let input = input.trim();

    let mut args = input.split_whitespace();

    let argf = args.next().unwrap_or("");

    match argf {

        "exit" => { println!("see ya next time! ;3");  break; }
            
        "cd" => {
        let new_dir = args.next().unwrap_or("/");
        if let Err(e) = std::env::set_current_dir(new_dir) {
            println!("\x1b[31mspade says your dir prolly dont exist.! cd: {}\x1b[0m", e);
        }
    }

        "" => continue,

        "help" => println!("hi! help prints out this, \n exit leaves the shell, \n and if you want to add aliases.. \n modify the source code! \n its very easy and intuitive!!"),
    
        command_name => { let status = Command::new(command_name).args(args).status(); 
            
            if status.is_err() {
                println!("\x1b[31mspade can't read > {argf} < !!\x1b[0m");
            }
        } 

    };
    }



}


