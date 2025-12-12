

use rand::Rng;

fn main() {
    let  mut coin=String::from("head");
    println!("Coin's position  at the start of the game is {}", coin);
    println!("Playin my turn");
    coin=comp_flip_coin();
    println!("Played my turn bro \nNow its your turn");
    coin=person_flip_coin(&coin);
    println!("Your turn is over \nMy turn now");
    coin=comp_flip_coin();
    println!("My turn is over \nThe final position of the coin is {}", coin);
    if coin== "head"{
        println!("I win bro");
    }
    else {
        println!("You win bro");
    }
    

}

fn comp_flip_coin()->String{
    let mut rng=rand::rng();
    let num=rng.random_range(0..2);
    if num==0{
        return String::from("head");
    }
    else  {
        return String::from("tail");
    }

}

fn person_flip_coin(coin:&str)->String{
    let mut input=String::new();
    println!("Enter your choice flip/noflip");
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    let input=input.trim().to_lowercase();
    if input=="flip" {
       println!("You flipped the coin");
       if coin=="head" {
        return String::from("tail");
        
       }
       else {
        return String::from("head");   
       }
       
    }
    else {
        println!("You chose not to flip the coin");
        coin.to_string()
    }
    
}
