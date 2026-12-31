fn main() {
    for grammar in [
        "grammars/Labels.g4",
        "grammars/LabelsAltDrift.g4",
        "grammars/LabelsElemDrift.g4",
    ] {
        dbt_antlr_codegen::Config::new(grammar)
            .listener(false)
            .ffi(true)
            .generate()
            .unwrap_or_else(|err| panic!("failed to generate {grammar}: {err}"));
    }
}
