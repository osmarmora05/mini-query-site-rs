use inquire::error::InquireResult;
use inquire::{Select, Text};

use crate::search_engine::SearchEngine;
use crate::utils::replace_spaces_with_plus;

pub fn run() -> InquireResult<()> {
    let url = run_interactive_prompts()?;
    webbrowser::open(&url).unwrap();

    Ok(())
}

fn run_interactive_prompts() -> InquireResult<String> {
    let domain = Text::new("Ingrese el dominio a buscar(optional)")
        .with_help_message("ej. ucc.edu.ni")
        .prompt()?;

    let domain = if !domain.is_empty() {
        Some(domain.trim().to_string())
    } else {
        None
    };

    let key_word = Text::new("Palabra clave a buscar")
        .with_help_message("ej. historia, carreras, contactos")
        .prompt()?;

    let engine_names = SearchEngine::names();
    let selected_engine = Select::new("Seleccione un motor de busqueda", engine_names).prompt()?;
    let engine = SearchEngine::from_name(selected_engine);

    let url = SearchEngine::generate_search_engine_url_with_site_and_key_word(
        engine,
        domain,
        replace_spaces_with_plus(key_word),
    );

    Ok(url)
}
