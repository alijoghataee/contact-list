use std::vec::Vec;
use std::io;

fn main() {
    let mut contact_list: Vec<Contact> = Vec::new();

    loop {
        println!("Chose an option:\n 1. Add Contact\n 2. View Contacts\n 3. Exit");
        let mut option = String::new();
        io::stdin().read_line(&mut option).expect("Failed to read line");
        let option: u32 = match option.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Wrong Option!");
                continue
            }

        };
    
        match option {
            1 => {
                let mut first_name = String::new();
                let mut last_name: String = String::new();
                let mut phone_number: String = String::new();
                println!("Enter Contact First Name: ");
                io::stdin().read_line(&mut first_name).expect("Failed to read line");
                println!("Enter Contact Last Name (Optional): ");
                io::stdin().read_line(&mut last_name).expect("Failed to read line");
                println!("Enter Contact Phone Number: ");
                io::stdin().read_line(&mut phone_number).expect("Failed to read line");
                let new_contact = Contact::new(first_name, Some(last_name), phone_number);
                contact_list.push(new_contact);
            },
            2 => continue,
            3 => break,
            _ => continue
        }
    
    
    
    }
    println!("{:?}",contact_list)
}

#[derive(Debug)]
struct Contact {
    first_name: String,
    last_name: Option<String>,
    phone_number: String,
}

impl Contact {
    fn new(first_name: String, last_name: Option<String>, phone_number: String) -> Contact {
        Contact {
            first_name,
            last_name,
            phone_number
        }
    }
}