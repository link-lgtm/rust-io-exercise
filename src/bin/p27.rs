// p27. 소유권 확인: 함수에 String 넘기기
//
// fn consume(s: String) 함수를 만들고,
// 입력받은 문자열을 넘긴 뒤, 넘긴 후에 원래 변수를 다시 출력하려고 해봐라.
//
// 목표:
// - 컴파일 에러를 직접 보기
//
// 연습 포인트:
// - String을 값으로 넘기면 소유권이 이동한다.

use std::io;

// TODO: fn consume(s: String)를 만들고 s를 출력해라.

fn consume(s: String) {
    let x = 1; 
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: input을 consume(input)으로 넘겨라.
    consume(input.clone()); 
    // TODO: 그 다음 println!("{input}")을 시도해서 컴파일 에러를 확인해라.
    println!("{}",input.trim()); 
}

