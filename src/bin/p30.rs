// p30. 미니 명령어 파서 만들기
//
// 한 줄 명령어를 입력받아 처리해라.
//
// 명령어:
// move w
// move a
// move s
// move d
// quit
//
// 출력 규칙:
// move w -> MOVE UP
// move a -> MOVE LEFT
// move s -> MOVE DOWN
// move d -> MOVE RIGHT
// quit -> QUIT
// 그 외 -> INVALID
//
// 예시 입력:
// move d
//
// 예시 출력:
// MOVE RIGHT
//
// 연습 포인트:
// - split_whitespace()
// - Vec<&str>
// - match

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");
    
    let x = input.split_whitespace().collect::<Vec<_>>().as_slice(); 
    // TODO: split_whitespace로 토큰을 만들고 명령어 패턴을 match해라.
    let com = match x {
        ["move", "w"] => {"MOVE UP"}, 
        ["move", "a"] => {"MOVE LEFT"}, 
        ["move", "s"] => {"MOVE DOWN"}, 
        ["move", "d"] => {"MOVE RIGHT"}, 
        ["quit"] => {"QUIT"}, 
        _ => {"INVALID"}, 
    }; 
    println!("com : {com}"); 

}

