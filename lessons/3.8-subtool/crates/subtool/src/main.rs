fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(subtool::run(std::env::args().collect()))
}
