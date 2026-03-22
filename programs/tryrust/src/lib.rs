use anchor_lang::prelude::*;

declare_id!("8312SfP9mnB8uAZq8uHdyd6wnavg8SRRQnXD7tacntt8");
const increment: u64 = 1;
#[program]
pub mod tryrust {
    use super::*;
    use std::collections::HashMap;
    pub fn initialize(ctx: Context<Initialize>, vector:Vec<u64>) -> Result<()> {
        let mut even_vector = Vec::new();

        for num in vector.iter() {
            if num % 2 == 0 {
                even_vector.push(num.to_owned());
            }
        }

        // Log the value corresponding to a key from the mapping
        for num in even_vector {
            msg!("Even number: {}", num);
        }

        for num in vector{
            msg!("Original number: {}", num);
        }
        

        Ok(())
    }

    pub fn age_checker(ctx: Context<Initialize>, age: u64) -> Result<()> {
    if age >= 18 {
        msg!("You are 18 years old or above");
    } else {
        msg!("You are below 18 years old");
    }
    Ok(())
 }

}

#[derive(Accounts)]
pub struct Initialize {}
