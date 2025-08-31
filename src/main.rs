#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(non_upper_case_globals)]
#![allow(deprecated)]
#![allow(unused_parens)]
#![allow(clippy::len_zero)]

use nom;
use nom::{
  IResult,
  Parser,
  bytes::complete::{tag, take_while_m_n},
  character::char,
  combinator::{map_res, value},
  sequence::preceded
};
use std::thread::sleep_ms;
use std::vec::Splice;
use encoding_rs;
use encoding_rs::{SHIFT_JIS, UTF_8};
use flight_plan::{
    ScenarioLine, 
    p_time, 
    p_comma,
    p_u32,
    p_jizz,
    p_scenario_line,
};
use std::path::Path;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};




pub fn p_nl(i: &[u8]) -> IResult<&[u8], &[u8]> {
    let p = nom::bytes::complete::tag("\n");
    p(i)
}

/*
fn read_bin_file(fp: &Path) -> Vec<u8>
{
    let mut file = match File::open(&fp)
    {
        Err(e)   => panic!{"fopen says fuck you: {e}"},
        Ok(file) => file,
    };

    read(fp);
    let mut reader        = BufReader::new(file);
    let mut cont: Vec<u8> = vec!();
    let n                 = reader.read_to_end(&mut cont);

    file.
    cont
}
    */

const RUN_PRINT: bool = false;
fn run(mut cont: &[u8]) 
{
    let mut rem: &[u8] = cont;
    let mut first_loop = true;

    while cont.len() > 0
    {
        let (rem , v) = match p_scenario_line(cont)
        {
            Ok( (r,v) ) => (r,v),
            Err( e ) => {
                    println!("lol u sukkkkk: {e}");
                    return;
            }
        };
        let t1 = v.entry_time;
        let t2 = v.departure_time;
        let t3 = v.unk1_time;

        if first_loop {
            if RUN_PRINT { println!("\n Parsed ts:\n\t{t1} {t2} {t3}") }
        }
        else {
            if RUN_PRINT { println!("\t{t1} {t2} {t3}") }
        }

        let (rem , _nl) = match p_nl(rem)
        {
            Ok( (r,v) ) => (r,v),
            Err( e ) => {
                    println!("lol u sukkkkk: {e}");
                    return;
            }
        };
        cont = rem;

        first_loop = false;
    }

}

const BASE_PATH: &str = "../atc/extract/files/data/";
fn main() -> Result<(), Box<dyn std::error::Error>>
{
    let stages = vec!["rjbb", "rjcc", "rjff", "rjgg", "rjtt"];

    for s in stages
    {
        eprint!("{s}: ");
        let mut print_comma = true;
        for i in [1,2,3]
        {
            eprint!("{i}");
            let path = format!("{BASE_PATH}{s}/traffic_{s}_{i}.dat");
            // println!("{path}");
            let cont_vec: Vec<u8> = std::fs::read(path).unwrap();
            let mut cont: &[u8] = cont_vec.as_ref();
            run(cont);
            if print_comma { eprint!(", "); sleep_ms(333); }
            print_comma = i != 2;
        };
        eprintln!("...OK!");
    };

    Ok( () )
}


/*
*
*
* EXAMPLE OF ERROR:
* EARLY RETURN A POINTER TO A VALUE ON A DEAD STACK
*
*
fn bee<'a>() -> Result<&'a u32, &'a u32> {
    let n = 123;
    boo(&n)?;
    Ok( &3 )
}


fn boo<'a>(x: &'a u32) -> Result<&'a u32, &'a u32> {
    // return Err("This returns early because it is the Error variant/COULD BE the error variant in the understanding of the compiler")
    return Err( &x )
}

*/

