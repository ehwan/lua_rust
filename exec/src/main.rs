use std::io::Write;

use lua_ir::LuaEnv;

fn main() {
    let mut env = LuaEnv::new();
    // env.eval_chunk(b"print('Hello, World!')").unwrap();

    let mut arg = std::env::args();
    arg.next();
    if let Some(filename) = arg.next() {
        let source = std::fs::read_to_string(&filename).expect("failed to read file");
        match env.eval_chunk(source.as_bytes()) {
            Ok(_) => {}
            Err(e) => {
                let message = e.to_error_message(&env);
                eprintln!("{}", message);
                std::process::exit(1);
            }
        }
        return;
    }

    loop {
        let mut input = String::new();

        if env.is_feed_pending() {
            print!(">> ");
        } else {
            print!("> ");
        }
        std::io::stdout().flush().unwrap();
        if std::io::stdin().read_line(&mut input).unwrap() == 0 {
            break;
        }

        match env.feed_line(input.as_bytes()) {
            Ok(_) => {}
            Err(e) => {
                let message = e.to_error_message(&env);
                eprintln!("{}", message);
            }
        }
    }
}
