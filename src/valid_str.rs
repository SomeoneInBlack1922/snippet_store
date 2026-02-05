use std::ops::Deref;


/// An &str wrapper of valid snippet name.
/// A valid snippet name is one that contains only ASCII letters, ASCII digits or ASCII '_' sign
pub struct ValidStr<'a>{
    internal_str_reference: &'a str
}

impl<'a> ValidStr<'a>{
    /// Returns a Ok(ValidStr) on sucess or Err(char) containing first invalid character
    pub fn validate(input: &'a str) -> Result<ValidStr<'a>, String>{
        let input_chars = input.chars();
        for character in input_chars{
            if 
            !character.is_ascii_alphanumeric() &&
            character != '_' {
                return Err(format!("Validation of name string '{}' failed\nCharacter {} is not allowed", input, character));
            }
        }
        return Ok(ValidStr { internal_str_reference: input });
    }
}

impl<'a> Deref for ValidStr<'a>{
    type Target = str;
    fn deref(&self) -> &Self::Target {
        self.internal_str_reference
    }
}