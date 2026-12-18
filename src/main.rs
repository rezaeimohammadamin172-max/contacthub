//محمد امین رضایی
// پروژه راست
//ContactHub

use std::io;
#[derive(Clone)]
struct Person {
    name: String,
    id: u32,
    phone_number: String,
    is_favorite: bool,
}
#[derive(Clone)]
struct Company {
    name: String,
    id: u32,
    phone_number: String,
}
#[derive(Clone)]
enum Contact {
    Person(Person),
    Company(Company),
}
trait Summary {
    fn summary(&self) -> String;
}
#[derive(Clone)]
struct ContactBook {
    contacts: Vec<Contact>,
    next_id: u32,
}

impl Summary for Contact {
    fn summary(&self) -> String {
        match self {
            Contact::Person(person) => {
                if person.is_favorite {
                    format!(
                        "{}\tPerson\t\t{} ★\t\t\t{}",
                        person.id, person.name, person.phone_number
                    )
                } else {
                    format!(
                        "{}\tPerson\t\t{}\t\t\t{}",
                        person.id, person.name, person.phone_number
                    )
                }
            }

            Contact::Company(company) => {
                format!(
                    "{}\tCompany\t\t{}\t\t\t{}",
                    company.id, company.name, company.phone_number
                )
            }
        }
    }
}
fn read_input(message: &str) -> Option<String> {
    println!("{}", message);

    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(0) => None,
        Ok(_) => Some(input.trim().to_string()),
        Err(_) => {
            println!("Error while reading input.");
            None
        }
    }
}

fn read_number(message: &str) -> Option<u32> {
    loop {
        match read_input(message) {
            Some(input) => match input.parse::<u32>() {
                Ok(number) => return Some(number),

                Err(_) => println!("Invalid number. Please enter a valid non-negative integer."),
            },

            None => return None,
        }
    }
}

fn find_contact(contacts: &Vec<Contact>, id: u32) -> Option<usize> {
    for i in 0..contacts.len() {
        match &contacts[i] {
            Contact::Person(person) => {
                if person.id == id {
                    return Some(i);
                }
            }

            Contact::Company(company) => {
                if company.id == id {
                    return Some(i);
                }
            }
        }
    }

    None
}
fn name_matches(full_name: &str, search_name: &str) -> bool {
    let mut name1 = String::new();
    let mut name2 = String::new();

    for ch in full_name.chars() {
        if ch >= 'A' && ch <= 'Z' {
            name1.push((ch as u8 + 32) as char);
        } else {
            name1.push(ch);
        }
    }

    for ch in search_name.chars() {
        if ch >= 'A' && ch <= 'Z' {
            name2.push((ch as u8 + 32) as char);
        } else {
            name2.push(ch);
        }
    }

    name1 == name2
}

impl ContactBook {
    fn add_conact(&mut self) -> Result<(), String> {
        let model = match read_input("Enter the kind of contact:\n1: Person\n2: Company") {
            Some(value) => value,
            None => return Err("Could not read contact type.".to_string()),
        };

        if model != "1" && model != "2" {
            return Err("Invalid contact type. enter 1 or 2".to_string());
        }

        let name = match read_input("Enter your name:") {
            Some(value) => value,

            None => return Err("Could not read name.".to_string()),
        };

        if name.is_empty() {
            return Err("Name cannot be empty.".to_string());
        }

        let phone_number = match read_input("Enter your phone number:") {
            Some(value) => value,
            None => return Err("Could not read phone number.".to_string()),
        };

        if phone_number.is_empty() {
            return Err("Phone number cannot be empty.".to_string());
        }

        let new_next_id = match self.next_id.checked_add(1) {
            Some(value) => value,
            None => return Err("No more contact ids can be created.".to_string()),
        };

        let id = self.next_id;
        let contact = if model == "1" {
            Contact::Person(Person {
                name: name,
                id: id,
                phone_number: phone_number,
                is_favorite: false,
            })
        } else {
            Contact::Company(Company {
                name: name,
                id: id,
                phone_number: phone_number,
            })
        };

        self.contacts.push(contact);
        self.next_id = new_next_id;
        println!("Contact added successfully");

        Ok(())
    }

    fn Display_Contacts(&self) {
        if self.contacts.len() == 0 {
            println!("The contact list is empty.");
        } else {
            println!("ID\tType\t\tName\t\t\tPhone");
            println!("------------------------------------------------------------");

            for i in 0..self.contacts.len() {
                println!("{}", self.contacts[i].summary());
            }
        }
    }

    fn search_contact(&self) -> Result<(), String> {
        let search_name = match read_input("Enter the name to search:") {
            Some(value) => value,

            None => return Err("Could not read search text.".to_string()),
        };

        if search_name.is_empty() {
            return Err("Search text cannot be empty.".to_string());
        }

        let mut found: Option<usize> = None;

        for i in 0..self.contacts.len() {
            let same = match &self.contacts[i] {
                Contact::Person(person) => name_matches(&person.name, &search_name),

                Contact::Company(company) => name_matches(&company.name, &search_name),
            };

            if same {
                found = Some(i);
                break;
            }
        }

        match found {
            Some(i) => {
                println!("ID\tType\t\tName\t\t\tPhone");
                println!("{}", self.contacts[i].summary());
                Ok(())
            }

            None => Err("No contact with that name was found.".to_string()),
        }
    }

    fn edit_contact(&mut self) -> Result<(), String> {
        let id = match read_number("Enter contact ID:") {
            Some(value) => value,
            None => return Err("Could not read contact id".to_string()),
        };
        let index = match find_contact(&self.contacts, id) {
            Some(value) => value,
            None => return Err("Contact not found.".to_string()),
        };
        println!("Current contact:");
        println!("{}", self.contacts[index].summary());

        let new_name = match read_input("enter new name (press Enter to keep current name):") {
            Some(value) => value,
            None => return Err("could not read new name".to_string()),
        };

        let new_phone =
            match read_input("enter new phone number (press Enter to keep current number):") {
                Some(value) => value,
                None => return Err("could not read new phone number".to_string()),
            };

        if new_name.is_empty() && new_phone.is_empty() {
            println!("no changes were made");
            return Ok(());
        }
        match &mut self.contacts[index] {
            Contact::Person(person) => {
                if new_name.is_empty() == false {
                    person.name = new_name;
                }

                if new_phone.is_empty() == false {
                    person.phone_number = new_phone;
                }
            }
            Contact::Company(company) => {
                if new_name.is_empty() == false {
                    company.name = new_name;
                }
                if new_phone.is_empty() == false {
                    company.phone_number = new_phone;
                }
            }
        }

        println!("contact updated successfully");

        Ok(())
    }

    fn delete_contact(&mut self) -> Result<(), String> {
        let id = match read_number("enter contact id:") {
            Some(value) => value,

            None => return Err("could not read contact id".to_string()),
        };
        let index = match find_contact(&self.contacts, id) {
            Some(value) => value,

            None => return Err("contact not found".to_string()),
        };
        let deleted_contact = self.contacts[index].clone();
        let mut new_contacts = Vec::new();

        for i in 0..self.contacts.len() {
            if i != index {
                new_contacts.push(self.contacts[i].clone());
            }
        }

        self.contacts = new_contacts;
        println!("deleted contact:");
        println!("{}", deleted_contact.summary());

        Ok(())
    }

    fn add_to_favorites(&mut self) -> Result<(), String> {
        let id = match read_number("enter contact ID:") {
            Some(value) => value,
            None => return Err("could not read contact id".to_string()),
        };
        let index = match find_contact(&self.contacts, id) {
            Some(value) => value,
            None => return Err("Contact not found.".to_string()),
        };

        match &mut self.contacts[index] {
            Contact::Person(person) => {
                if person.is_favorite == true {
                    return Err("This person is already in favorites.".to_string());
                }
                person.is_favorite = true;
                println!("Person added to favorites.");

                Ok(())
            }
            Contact::Company(_) => Err("Only persons can be added to favorites.".to_string()),
        }
    }

    fn remove_from_favorites(&mut self) -> Result<(), String> {
        let id = match read_number("enter contact id:") {
            Some(value) => value,
            None => return Err("could not read contact ID".to_string()),
        };

        let index = match find_contact(&self.contacts, id) {
            Some(value) => value,

            None => return Err("contact not found".to_string()),
        };

        match &mut self.contacts[index] {
            Contact::Person(person) => {
                if person.is_favorite == false {
                    return Err("this person is not in favorites".to_string());
                }
                person.is_favorite = false;
                println!("person removed from favorites");
                Ok(())
            }
            Contact::Company(_) => Err("companies do not have a favorites status".to_string()),
        }
    }
}

fn main() {
    let mut contact_book = ContactBook {
        contacts: Vec::new(),
        next_id: 1,
    };

    loop {
        println!("\n===== CONTACTHUB =====");

        println!("1. add Contact");
        println!("2. display Contacts");
        println!("3. search Contact");
        println!("4. edit Contact");
        println!("5. delete Contact");
        println!("6. add to Favorites");
        println!("7. remove from Favorites");
        println!("8. exit");

        let choice = match read_number("enter your choice:") {
            Some(number) => number,

            None => {
                println!("input ended");
                break;
            }
        };

        if choice == 8 {
            println!("goodbye");
            break;
        }

        let result = if choice == 1 {
            contact_book.add_conact()
        } else if choice == 2 {
            contact_book.Display_Contacts();
            Ok(())
        } else if choice == 3 {
            contact_book.search_contact()
        } else if choice == 4 {
            contact_book.edit_contact()
        } else if choice == 5 {
            contact_book.delete_contact()
        } else if choice == 6 {
            contact_book.add_to_favorites()
        } else if choice == 7 {
            contact_book.remove_from_favorites()
        } else {
            println!("invalid menu choice, enter a number from 1 to 8");
            Ok(())
        };
    }
}
