// p08. 숫자가 아니면 에러 출력하기
//
// 정수를 입력받고, 파싱 성공이면 OK: 숫자, 실패면 INVALID NUMBER를 출력해라.
//
// 예시 입력:
// abc
//
// 예시 출력:
// INVALID NUMBER
//
// 연습 포인트:
// - Result
// - match

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");
    
    match input.trim().parse::<i32>() {
        Ok(v) => {println!("{} is valid number.",v);},
        _ => {println!("INVALID NUBMER");}
    }
    // TODO: input.trim().parse::<i32>() 결과를 match로 처리해라.
}

