fn main() {
        let mut s1 = String::from ("Hello");
            modify_string(&mut s1);
}

fn modify_string(some_string :&mut String){

        
        some_string.push_str("music");
            println!("the entered string is {some_string}");
}
