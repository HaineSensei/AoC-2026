#![feature(const_trait_impl, const_array)]

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod shared;

use shared::Real;

fn main() {
    println!("Day 1 Part 1");
    day01::a::solve::<Real>();
    println!();
    println!("Part 2");
    day01::b::solve::<Real>();
    println!();
    println!("Day 2 Part 1");
    day02::a::solve::<Real>();
    println!();
    println!("Part 2");
    day02::b::solve::<Real>();
}
