// RPG Combat Simulator for our PPLANG Rust Assignment
// This program demonstrates fundamental Rust concepts based on the rubric.

use std::io;
use std::io::Write;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// ANSI color and style codes for the terminal UI
const RESET:  &str = "\x1b[0m";
const BOLD:   &str = "\x1b[1m";
const GREEN:  &str = "\x1b[32m";
const RED:    &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const CYAN:   &str = "\x1b[36m";
const WHITE:  &str = "\x1b[37m";

// Helper function to clear the terminal screen
fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap();
}

// Helper function to build a 10-block visual health bar
fn health_bar(current: &i32, max: &i32) -> String {
    // Requirement B: Using multiplication and division arithmetic to scale the health bar to 10 blocks
    let filled: i32 = (*current * 10) / *max;
    // Requirement B: Using subtraction to figure out how many empty blocks are left
    let empty: i32 = 10 - filled;

    let mut bar: String = String::from("[");
    // Requirement B: Using compound assignment (+=) to build the string
    for _ in 0..filled { bar += "\x1b[32m█\x1b[0m"; }
    for _ in 0..empty  { bar += "\x1b[31m░\x1b[0m"; }
    bar += "]";
    bar
}

// Requirement D: Subprogram for rolling a d18 dice.
// It accepts the PRNG seed by mutable reference (&mut) so the state advances on every call.
// It explicitly returns an i32 value between 1 and 18.
// We used a Xorshift64 algorithm here to get random numbers without needing any external crates.
fn roll_d18(seed: &mut u64) -> i32 {
    // Requirement B: Using XOR and bit-shift arithmetic operators for our random number algorithm
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;

    // Requirement B: Using modulo arithmetic to map the output to our 1 to 18 dice range
    (*seed % 18) as i32 + 1
}

// Requirement D: Subprogram to display the current battle status.
// It takes the player and monster stats by reference to demonstrate pass-by-reference.
// It doesn't return a value.
fn display_status(
    player_name:  &str, player_hp:  &i32, player_max:  &i32,
    monster_name: &str, monster_hp: &i32, monster_max: &i32,
) {
    let p_bar: String = health_bar(player_hp,  player_max);
    let m_bar: String = health_bar(monster_hp, monster_max);

    println!("{}+========================================+{}", WHITE, RESET);

    let player_row: String = format!(
        "  {}{:<14}{} {} {}{:>3} HP{}",
        GREEN, player_name, RESET,
        p_bar,
        GREEN, player_hp, RESET
    );
    println!("{}|{} {}{}|{}", WHITE, RESET, player_row, WHITE, RESET);

    let monster_row: String = format!(
        "  {}{:<14}{} {} {}{:>3} HP{}",
        RED, monster_name, RESET,
        m_bar,
        RED, monster_hp, RESET
    );
    println!("{}|{} {}{}|{}", WHITE, RESET, monster_row, WHITE, RESET);

    println!("{}+========================================+{}", WHITE, RESET);
}

// Requirement D: Subprogram to calculate attack damage.
// It accepts parameters by value and explicitly returns an i32.
fn calculate_damage(base_damage: i32, multiplier: i32) -> i32 {
    // Requirement B: Using the multiplication arithmetic operator
    let raw: i32 = base_damage * multiplier;

    // Requirement B: Using the modulo arithmetic operator to add a small variance (0-4) to the damage
    let variance: i32 = (base_damage % 5) + 1;

    // Requirement B: Using the addition arithmetic operator to get the final total
    let final_damage: i32 = raw + variance;

    final_damage
}

fn main() {
    clear_screen();

    // Print the ASCII art banner
    println!("{}{}", YELLOW, BOLD);
    println!(r"        /\                   /\        ");
    println!(r"       /  \    ⚔  R P G  ⚔ /  \       ");
    println!(r"      / /\ \  C O M B A T / /\ \      ");
    println!(r"     /_/  \_\ S I M U L A /_/  \_\    ");
    println!(r"    |   /\   |  T  O  R  |   /\   |   ");
    println!(r"    |__/  \__|___________|__/  \__|   ");
    println!("{}", RESET);

    // Requirement A: Data types and variable declarations.
    // We explicitly typed our variables (String, i32, bool) for educational clarity.
    // We use 'let mut' for variables that need to change state during combat since Rust is immutable by default.

    // Requirement A: Using the String type for our entity names
    let player_name: String = String::from("Hero");

    // Requirement A: Another String type for the monster's name
    let monster_name: String = String::from("Dragon");

    // Requirement A: Using the i32 type for health points
    // Requirement B: Using the standard assignment operator to initialize it
    let mut player_hp: i32 = 80;

    // Requirement A: Mutable i32 for the monster's health
    let mut monster_hp: i32 = 100;

    // We setup some max HP constants to help calculate the health bars later
    let player_max_hp:  i32 = 80;
    let monster_max_hp: i32 = 100;

    // Requirement A: Immutable i32 values for base damage stats
    let player_base_damage:  i32 = 15;
    let monster_base_damage: i32 = 12;

    // Requirement A: Using the bool type to track if the player is defending. 
    // This toggles each round so it needs to be mutable.
    let mut player_defending: bool;

    // Requirement A: Using an i32 to count down the cooldown rounds for the Power Attack.
    let mut power_attack_cooldown: i32 = 0;

    // Initialize the PRNG seed once using the system clock
    let epoch: std::time::Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();
    // Requirement B: Using addition to combine time components for our random seed
    let mut rng_seed: u64 = epoch.as_secs()
        .wrapping_mul(1_000_000_007)
        .wrapping_add(epoch.subsec_nanos() as u64);
    // Guard against a zero seed just in case
    if rng_seed == 0 { rng_seed = 0xDEAD_BEEF_CAFE_1337; }

    println!(
        "{}{}  ⚔  {}{}{} vs {}{}{} — Battle Begins!  ⚔{}",
        BOLD, WHITE,
        GREEN, player_name, WHITE,
        RED, monster_name, WHITE,
        RESET
    );
    println!();
    sleep(Duration::from_millis(1200));

    // Requirement C: Using a while loop for iteration. This pretest loop checks the condition before each round.
    // Requirement B: We use the logical AND (&&) operator and relational greater-than (>) operators to keep fighting as long as both are alive.
    while player_hp > 0 && monster_hp > 0 {

        clear_screen();

        // Requirement D: Calling our display_status subprogram and passing the variables by reference
        display_status(
            &player_name,  &player_hp,  &player_max_hp,
            &monster_name, &monster_hp, &monster_max_hp,
        );

        // Requirement B: Using the relational greater-than operator to check if the power attack is cooling down
        if power_attack_cooldown > 0 {
            println!(
                "  {}Power Attack on cooldown — {} round(s) remaining.{}",
                RED, power_attack_cooldown, RESET
            );
        } else {
            println!(
                "  {}Power Attack is {}READY{}!{}",
                WHITE, GREEN, WHITE, RESET
            );
        }

        println!("\n{}Your turn! Choose an action:{}", CYAN, RESET);
        println!("  {}1{} — Attack       {}(roll d18: 12+ hits, else fumble){}", YELLOW, RESET, WHITE, RESET);
        println!("  {}2{} — Defend        {}(roll d18: 1-5 fail | 6-11 block | 12-18 counter){}", YELLOW, RESET, WHITE, RESET);

        // Requirement B: Another relational check to grey out the Power Attack menu option when it's on cooldown
        if power_attack_cooldown > 0 {
            println!(
                "  {}\x1b[2m3 — Power Attack  (on cooldown: {} round(s) left)\x1b[0m{}",
                RED, power_attack_cooldown, RESET
            );
        } else {
            println!(
                "  {}3{} — Power Attack  {}(double damage, costs 10 HP | 2-round cooldown){}",
                YELLOW, RESET, WHITE, RESET
            );
        }

        // Get the player's choice from the console
        print!("\n{}Enter choice:{} ", BOLD, RESET);
        io::stdout().flush().unwrap();

        let mut input: String = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let choice: &str = input.trim();

        // Requirement B: Using the standard assignment operator
        // Requirement A: Assigning a boolean value to reset the defense stance each round
        player_defending = false;

        // Requirement C: We use a match statement here for selection.
        // Rust makes sure this is exhaustive, so every possible input is handled cleanly.
        match choice {
            "1" => {
                // Player chooses to attack
                // Requirement D: Calling our roll_d18 subprogram and passing the seed by reference
                let roll: i32 = roll_d18(&mut rng_seed);
                println!(
                    "\n{}🎲  You rolled a {}{}{}!{}",
                    WHITE, YELLOW, roll, WHITE, RESET
                );
                sleep(Duration::from_millis(600));

                // Requirement B: Checking if the roll hit using a relational operator
                if roll >= 12 {
                    // Requirement D: Calling calculate_damage and passing values normally
                    let damage: i32 = calculate_damage(player_base_damage, 1);

                    // Requirement B: Using the compound assignment operator to subtract health
                    monster_hp -= damage;

                    println!(
                        "{}⚔  Hit! {} attacks {} for {}{}{} damage!{}",
                        CYAN, player_name, monster_name,
                        YELLOW, damage, CYAN, RESET
                    );
                } else {
                    // The player fumbles and hurts themselves
                    // Requirement B: Using integer division arithmetic for fumble damage calculation
                    let fumble_damage: i32 = player_base_damage / 3;

                    // Requirement B: Applying the damage to the player with compound assignment
                    player_hp -= fumble_damage;

                    println!(
                        "{}💨  Fumble! {} trips and takes {}{}{} self-damage!{}",
                        RED, player_name,
                        YELLOW, fumble_damage, RED, RESET
                    );
                }
            }
            "2" => {
                // Player chooses to defend
                // Requirement D: Rolling the dice for the defend check
                let roll: i32 = roll_d18(&mut rng_seed);
                println!(
                    "\n{}🎲  You rolled a {}{}{}!{}",
                    WHITE, YELLOW, roll, WHITE, RESET
                );
                sleep(Duration::from_millis(600));

                // Requirement B: We use relational operators (>= and <=) and logical AND (&&) to check the roll ranges
                if roll >= 1 && roll <= 5 {
                    // Total failure block
                    // Requirement A: Explicit boolean assignment
                    player_defending = false;
                    println!(
                        "{}✗  Defense failed! {} is wide open this round!{}",
                        RED, player_name, RESET
                    );
                } else if roll >= 6 && roll <= 11 {
                    // Partial success block
                    // Requirement A: Explicit boolean assignment
                    player_defending = true;
                    println!(
                        "{}🛡  Partial block! {} raises their guard and takes half damage.{}",
                        CYAN, player_name, RESET
                    );
                } else {
                    // Perfect defense block (12-18 roll) — blocks and hits back!
                    // Requirement A: Explicit boolean assignment
                    player_defending = true;

                    // Requirement B: Integer division arithmetic for the counter attack
                    let weak_hit: i32 = player_base_damage / 2;

                    // Requirement B: Dealing the counter damage with a compound assignment
                    monster_hp -= weak_hit;

                    println!(
                        "{}✦  Perfect defense! {} blocks AND counters {} for {}{}{} damage!{}",
                        GREEN, player_name, monster_name,
                        YELLOW, weak_hit, GREEN, RESET
                    );
                }
            }
            "3" => {
                // Player chooses to use a Power Attack
                // Requirement B: Enforcing the cooldown check using a relational operator
                if power_attack_cooldown > 0 {
                    println!(
                        "\n{}⚠  Power Attack is on cooldown for {} more round(s)!{}",
                        RED, power_attack_cooldown, RESET
                    );
                } else {
                    // Requirement D: Calling calculate_damage with a multiplier of 2
                    let damage: i32 = calculate_damage(player_base_damage, 2);

                    // Requirement B: Applying the heavy damage to the monster
                    monster_hp -= damage;

                    // Requirement B: Applying the recoil damage to the player
                    player_hp -= 10;

                    // Requirement B: Starting the cooldown counter via standard assignment
                    power_attack_cooldown = 2;

                    println!(
                        "\n{}💥  {} unleashes a POWER ATTACK for {}{}{} damage! (Costs 10 HP){}",
                        YELLOW, player_name,
                        CYAN, damage, YELLOW, RESET
                    );
                    println!(
                        "{}    Power Attack cooling down for 2 rounds.{}",
                        RED, RESET
                    );
                }
            }
            // Requirement C: The wildcard arm handles any invalid user input safely
            _ => {
                println!(
                    "\n{}⚠  Invalid choice — you hesitate and lose your turn!{}",
                    RED, RESET
                );
            }
        }

        // Dramatic pause before the monster's counter-attack
        sleep(Duration::from_millis(1000));

        // The monster strikes back if it survived the player's turn
        // Requirement B: Using relational operators and a logical AND (&&) check
        if monster_hp > 0 && player_hp > 0 {
            // Requirement D: Calling roll_d18 for the monster's turn
            let monster_roll: i32 = roll_d18(&mut rng_seed);
            println!(
                "\n{}🎲  {} rolls a {}{}{}!{}",
                WHITE, monster_name, RED, monster_roll, WHITE, RESET
            );
            sleep(Duration::from_millis(600));

            // Requirement B: Relational check to see if the monster completely misses
            if monster_roll <= 4 {
                println!(
                    "{}💨  {} swings wildly and misses completely!{}",
                    CYAN, monster_name, RESET
                );
            } else {
                // Requirement D: Calculating the monster's base damage
                let mut monster_damage: i32 = calculate_damage(monster_base_damage, 1);

                // Requirement B: Checking for a critical hit using a relational operator
                if monster_roll >= 16 {
                    // Requirement B: Doubling the damage via multiplication arithmetic
                    monster_damage = monster_damage * 2;
                    println!(
                        "{}💢  CRITICAL HIT! {} rears up for massive damage!{}",
                        RED, monster_name, RESET
                    );
                }

                // Requirement B: Checking our boolean variable to see if the player is defending
                // Requirement A: Demonstrating a boolean used in a conditional
                if player_defending {
                    // Requirement B: Using division arithmetic to cut the damage in half
                    monster_damage = monster_damage / 2;
                    println!(
                        "{}🛡  {} attacks but {} is defending! Only {}{}{} damage gets through.{}",
                        RED, monster_name, player_name,
                        YELLOW, monster_damage, RED, RESET
                    );
                } else {
                    println!(
                        "{}🐉  {} counter-attacks {} for {}{}{} damage!{}",
                        RED, monster_name, player_name,
                        YELLOW, monster_damage, RED, RESET
                    );
                }

                // Requirement B: Dealing the final calculated damage to the player
                player_hp -= monster_damage;
            }
        }

        // Clamping HP to 0 so we never display negative health bars
        // Requirement B: Guarding against negative HP with a relational operator
        if player_hp < 0 {
            // Requirement B: Straight assignment
            player_hp = 0;
        }
        if monster_hp < 0 {
            monster_hp = 0;
        }

        // Tick the Power Attack cooldown down by 1 at the end of every round
        // Requirement B: We only decrement when it's active using a relational check
        if power_attack_cooldown > 0 {
            // Requirement B: Advancing the cooldown with a compound assignment
            power_attack_cooldown -= 1;
        }

        sleep(Duration::from_millis(1200));
    }

    // The battle is over! Time to determine the outcome.
    // Requirement B: Checking who survived using relational operators
    clear_screen();

    // Requirement D: Calling our display_status subprogram one last time
    display_status(
        &player_name,  &player_hp,  &player_max_hp,
        &monster_name, &monster_hp, &monster_max_hp,
    );

    println!();
    if player_hp > 0 {
        println!("{}{}  🏆  {} is VICTORIOUS!  🏆{}", BOLD, GREEN, player_name, RESET);
    } else if monster_hp > 0 {
        println!("{}{}  💀  {} was defeated...  💀{}", BOLD, RED, player_name, RESET);
    } else {
        // Both reached 0 in the exact same round
        println!("{}{}  ⚡  A DRAW! Both fighters fall simultaneously!  ⚡{}", BOLD, YELLOW, RESET);
    }
    println!();
}