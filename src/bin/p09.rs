// p09. 공백으로 나뉜 두 정수 더하기
//
// 한 줄에 들어온 두 정수의 합을 출력해라.
//
// 예시 입력:
// 3 5
//
// 예시 출력:
// 8
//
// 연습 포인트:
// - split_whitespace()
// - parse::<i32>()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: 공백 기준으로 토큰 2개를 꺼내서 정수로 바꾸고 더해라.
    let number_vec : Vec<i32> = input.split_whitespace().map(|s| s.parse::<i32>().expect("only number")).collect(); 
    assert!(number_vec.len()==2,"len must be two"); 
    println!("{} + {} = {}", number_vec[0], number_vec[1], number_vec[0]+number_vec[1]); 
}   

