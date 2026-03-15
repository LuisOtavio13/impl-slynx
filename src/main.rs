use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser as ClapParser;
use slynx::SlynxContext;
use slynx::checker::TypeChecker;
use slynx::hir::SlynxHir;
use slynx::lexer::Lexer;
use slynx::parser::Parser;
#[derive(ClapParser, Debug)]
#[command(name = "slynx")]
#[command(about = "Slynx Compiler")]
struct Args {
    #[arg(short, long)]
    input: PathBuf,
    #[arg(long)]
    no_ir: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let entry = Arc::new(args.input);
    let context = SlynxContext::new(entry)?;
    if args.no_ir {
        let source = context.get_entry_point_source();
        let tokens = Lexer::tokenize(source)?;
        let decls = Parser::new(tokens).parse_declarations()?;
        let mut hir = SlynxHir::new();
        hir.generate(decls)?;
        TypeChecker::check(&mut hir)?;
        return Ok(());
    }
    context.start_compilation()?;
    Ok(())
}