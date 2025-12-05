use std::fs::File;
use std::io::{self,BufRead};

fn part1() -> io::Result<i32>{
    let mut dial_hit = 0;
    // let file = File::open("day1_input")?;
    let file = File::open("test_input")?;
    let reader = io::BufReader::new(file);
    let mut current_position: i32 = 50;
    let mut direction:char;
    let mut dir_mult: i32 = -1;
    
    for line in reader.lines() {
        let line = line?;
        direction = line.chars().next().unwrap();
        if direction == 'L'{
            dir_mult = -1;
        }
        else if direction == 'R'{
            dir_mult = 1;
        }
        let tmp: String = line.chars().skip(1).collect();
        let movement: i32 = tmp.parse().unwrap();
        current_position += dir_mult*movement;
        // println!("{}",current_position);
        println!("before {} {} {} {}",line,direction,current_position,dial_hit);  
        // if current_position == 0{
        //     dial_hit += 1;
        // }
        // else if current_position == 100 {
        //     dial_hit += 1;
        // }
        if current_position > 99{
            // dial_hit +=1;
            current_position = current_position % 100;
        }
        else if current_position < 0{
            // dial_hit +=1;
            current_position = (100 + current_position) % 100;
        }
        if current_position == 0{
            dial_hit += 1;
        }
        println!("after {} {} {} {}",line,direction,current_position,dial_hit);  

    }

    Ok(dial_hit)   
}

fn part2() -> io::Result<i32>{
    let mut dial_hit = 0;
    let file = File::open("day1_input")?;
    let reader = io::BufReader::new(file);
    let mut current_position: i32 = 50;
    let mut direction:char;
    let mut remove_next = 0;
    let mut dir_mult: i32 = -1;
    let mut add_module = 0; 
    for line in reader.lines() {
        let line = line?;
        direction = line.chars().next().unwrap();
        if direction == 'L'{
            dir_mult = -1;
        }
        else if direction == 'R'{
            dir_mult = 1;
        }
        let tmp: String = line.chars().skip(1).collect();
        let mut movement: i32 = tmp.parse().unwrap();
        add_module = movement/100;
        current_position += dir_mult*(movement % 100);
        // println!("{} {} {}",current_position,movement,add_module);
        // movement = movement - add_module*100;
        // println!("{}",current_position);
        // println!("before {} {} {} {}",line,direction,current_position,dial_hit);  
        if current_position == 0{
            dial_hit += 1-remove_next;
            remove_next = 1;
        }
        else if current_position == 100 {
            current_position = 0;
            dial_hit += 1-remove_next;
            remove_next=1;
        }
        else if current_position > 99{
            dial_hit +=1-remove_next;
            current_position = current_position % 100;
            remove_next = 0;
        }
        else if current_position < 0{
            dial_hit +=1-remove_next;
            current_position = (100 + current_position) % 100;
            remove_next = 0;
        }
        else{
            remove_next = 0;
        }
        dial_hit += add_module;
        // if current_position == 0{
            // dial_hit += 1;
        // }
        println!("after {} {} {} {}",line,direction,current_position,dial_hit);  

    }

    Ok(dial_hit)   
}

fn main() -> io::Result<()>{
    let part1_result = part1()?;
    println!("{}",part1_result);
    let part2_result = part2()?;
    println!("{}",part2_result);
    Ok(())
}