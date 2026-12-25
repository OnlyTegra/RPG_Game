use rand::{prelude::*, random_range};
use std::cmp::Ordering;
use std::{
    io::{self, Read},
    range,
};

fn main() {
    let mut hp_giocatore: i32 = 100;
    let mut hp_computer: i32 = 100;
    loop {
        println!("-------------------");
        println!("Inserisci la mossa che vuoi fare");
        println!("1. Attacca");
        println!("2. Cura");
        println!("3. Colpo Pesante");
        println!("-------------------");
        println!("Salute Giocatore: {hp_giocatore}");
        println!("Salute Nemico: {hp_computer}");

        let mut mossa = String::new();

        io::stdin().read_line(&mut mossa).expect("Errore");

        let mossa: u32 = match mossa.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        //TODO: Usare match anziché If / Else

        if mossa == 1 {
            hp_computer -= 10;
            println!("Hai tolto 10 di vita al tuo nemico! Salute Nemico: {hp_computer}");
        } else if mossa == 2 {
            let prob = rand::rng().random_range(1..=2);
            if prob == 1 {
                hp_giocatore += 5;
                println!(
                    "Sei riuscito a curarti di 5 punti salute! Salute Attuale: {hp_giocatore}"
                );
            } else {
                println!("La cura non ha avuto effetto");
            }
        } else if mossa == 3 {
            let prob = rand::rng().random_range(1..=5);
            if prob == 1 {
                hp_computer -= 20;
                println!("Sei riuscito a fare critico! Doppi Danni! Salute Nemico: {hp_computer}");
            } else {
                hp_giocatore -= 10;
                println!(
                    "Provando a fare critico ti sei fatto male da solo, salute attuale: {hp_giocatore}"
                );
            }
        }

        let mossa_pc = rand::rng().random_range(1..=3);
        println!("----------------TURNO NEMICO-----------------");

        if mossa_pc == 1 {
            hp_giocatore -= 10;
            println!("Il nemico ti ha tolto 10 punti salute. Salute Giocatore: {hp_giocatore}");
        } else if mossa_pc == 2 {
            let prob = rand::rng().random_range(1..=2);
            if prob == 1 {
                hp_computer += 5;
                println!(
                    "Il tuo nemico é riuscito a curarsi di 5 punti salute. Salute Nemico: {hp_computer}"
                );
            } else {
                println!("La cura non ha avuto effetto sul tuo nemico");
            }
        } else if mossa_pc == 3 {
            let prob = rand::rng().random_range(1..=5);
            if prob == 1 {
                hp_giocatore -= 20;
                println!(
                    "Il nemico é riuscito a farti critico! Doppi Danni! Salute Del giocatore: {hp_giocatore}"
                );
            } else {
                hp_computer -= 10;
                println!(
                    "Provando a fare critico il tuo nemico si é fatto male da solo, salute nemico: {hp_computer}"
                );
            }
        }

        // ! sisstemare Logica di controllo.

        if hp_computer <= 0 {
            println!("Hai vinto il gioco!");
            break;
        } else if hp_giocatore <= 0 {
            println!("Game Over, ha vinto il nemico.");
            break;
        }
    }
    
    let mut pausa = String::new();
    let _ = io::stdin().read_line(&mut pausa);
}


