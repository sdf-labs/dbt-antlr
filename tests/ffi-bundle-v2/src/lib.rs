//! Second `dbt_antlr_runtime::ffi` `cdylib` bundle with evolved `Labels`
//! grammars for simultaneous `dlopen` isolation and schema-drift tests.

#[rustfmt::skip]
mod generated {
    #![allow(clippy::all, warnings)]

    pub mod labelslexer {
        include!(concat!(env!("OUT_DIR"), "/labelslexer.rs"));
    }
    pub mod labelsparser {
        include!(concat!(env!("OUT_DIR"), "/labelsparser.rs"));
    }
    pub mod labelsparser_ffi {
        include!(concat!(env!("OUT_DIR"), "/labelsparser_ffi.rs"));
    }

    pub mod labelsaltdriftlexer {
        include!(concat!(env!("OUT_DIR"), "/labelsaltdriftlexer.rs"));
    }
    pub mod labelsaltdriftparser {
        include!(concat!(env!("OUT_DIR"), "/labelsaltdriftparser.rs"));
    }
    pub mod labelsaltdriftparser_ffi {
        include!(concat!(env!("OUT_DIR"), "/labelsaltdriftparser_ffi.rs"));
    }

    pub mod labelselemdriftlexer {
        include!(concat!(env!("OUT_DIR"), "/labelselemdriftlexer.rs"));
    }
    pub mod labelselemdriftparser {
        include!(concat!(env!("OUT_DIR"), "/labelselemdriftparser.rs"));
    }
    pub mod labelselemdriftparser_ffi {
        include!(concat!(env!("OUT_DIR"), "/labelselemdriftparser_ffi.rs"));
    }
}

dbt_antlr_runtime::ffi::export_grammars! {
    "labels" => generated::labelsparser_ffi::GRAMMAR,
    "labels_alt_drift" => generated::labelsaltdriftparser_ffi::GRAMMAR,
    "labels_elem_drift" => generated::labelselemdriftparser_ffi::GRAMMAR,
}
