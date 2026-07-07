// p07. 한 줄에서 정수 하나 파싱하기
//
// 입력받은 숫자에 1을 더해서 출력해라.
//
// 예시 입력:
// 41
//
// 예시 출력:
// 42
//
// 연습 포인트:
// - trim()
// - parse::<i32>()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("any line"); 
    let c = input.trim().parse::<i32>().expect("can't parse"); 
    println!("{}",c+1); 

    // TODO: 정수로 파싱하고 1을 더해서 출력해라.
}

