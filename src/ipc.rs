use std::sync::mpsc;

pub type ArgCallback = Box<dyn Fn(&[String]) -> String>;

#[derive(Default)]
pub struct Args {
    inner: Option<Vec<String>>,
    operation: String,
    available_operations: Vec<(String, ArgCallback, usize)>,
}

impl Args {
    pub fn new(args: &[String]) -> Self {
        Self {
            inner: Some(args.to_vec()),
            ..Default::default()
        }
    }

    pub fn add_operation(
        mut self,
        operation: impl Into<String>,
        args_length: usize,
        callback: impl Fn(&[String]) -> String + 'static,
    ) -> Self {
        self.available_operations
            .push((operation.into(), Box::new(callback), args_length));
        self
    }

    pub fn parse(mut self) -> Result<String, String> {
        let mut args = self.inner.take().unwrap();
        if args.is_empty() {
            return Err("Expected an operation".to_string());
        }

        let op = args.remove(0);

        let Some((_, cb, len)) = self
            .available_operations
            .iter()
            .find(|(name, _, _)| name.as_str() == op)
        else {
            return Err(format!("Unknown operation: {op}"));
        };

        if args.len() != *len {
            return Err(format!(
                "Invalid number of arguments. Expected {}, got {}",
                len,
                args.len()
            ));
        }

        let out = cb(args.as_slice());
        Ok(out)
    }
}
