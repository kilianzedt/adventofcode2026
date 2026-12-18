macro_rules! resource {
    ($file: literal) => {
        include_str!(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/rsc/",
                $file
            )
        )
    };
}

pub(crate) use resource;