use super::terminal;
use crate::system_info;

pub fn run() -> ! {
    terminal::write_line("");
    terminal::write_line("VNU interactive terminal ready. Type 'help' for commands.");
    let mut buffer = [0u8; 128];

    loop {
        terminal::write_str("VoidX> ");
        let length = terminal::read_line(&mut buffer);
        let input = core::str::from_utf8(&buffer[..length]).unwrap_or("").trim();

        if input.is_empty() {
            continue;
        } else if input.eq_ignore_ascii_case("help") {
            terminal::write_line("Available commands:");
            terminal::write_line("  help     - show this command list");
            terminal::write_line("  clear    - clear the screen");
            terminal::write_line("  info     - show detected hardware information");
            terminal::write_line("  mem      - show physical memory statistics");
            terminal::write_line("  tests    - run PMM allocation safety tests");
            terminal::write_line("  version  - show VNU version");
            terminal::write_line("  echo ... - print text");
        } else if input.eq_ignore_ascii_case("clear") {
            terminal::clear();
        } else if input.eq_ignore_ascii_case("info") {
            system_info::print_dashboard();
        } else if input.eq_ignore_ascii_case("mem") {
            system_info::print_memory();
        } else if input.eq_ignore_ascii_case("tests") {
            crate::run_pmm_tests();
        } else if input.eq_ignore_ascii_case("version") {
            terminal::write_line("VoidX VNU v0.1 - interactive console prototype");
        } else if input.len() >= 5 && input[..5].eq_ignore_ascii_case("echo ") {
            terminal::write_line(&input[5..]);
        } else {
            terminal::write_str("Unknown command: ");
            terminal::write_line(input);
            terminal::write_line("Type 'help' to see available commands.");
        }
    }
}