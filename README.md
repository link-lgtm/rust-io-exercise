# Rust 문자열 입출력 드릴 30개

목표는 `stdin -> String -> &str -> char -> bytes -> parse -> Result/Option` 흐름을 손에 붙이는 것이다.

각 문제 파일은 `src/bin/p01.rs`부터 `src/bin/p30.rs`까지 있다. 정답 코드는 일부러 넣지 않았다. 파일을 열고 TODO를 직접 채우면 된다.

## 실행 방법

프로젝트 루트에서:

```bash
cargo run --bin p01
cargo run --bin p02
cargo run --bin p30
```

컴파일만 확인:

```bash
cargo check --bins
```

처음에는 `unwrap()`이나 `expect()`를 써도 된다. 한 번 통과한 뒤에는 `match`, `if let`, `Result`, `Option`으로 고쳐보는 식으로 다시 풀면 좋다.

## 추천 순서

- 1~11번: 기본 문자열 입력, trim, parse, Result
- 12~17번: UTF-8, byte와 char 차이
- 18~23번: split, contains, starts_with, replace
- 24~30번: String 조립, 함수 인자, Option, 미니 파서

## 문제 목록

### 1. 한 줄 그대로 출력하기

입력 한 줄을 받아서 그대로 출력해라.

입력:

```text
hello rust
```

출력:

```text
hello rust
```

연습 포인트: `String::new()`, `io::stdin().read_line(&mut s)`.

### 2. 앞뒤 공백 제거하기

입력 한 줄을 받아서 앞뒤 공백을 제거하고 출력해라.

입력:

```text
   hello rust    
```

출력:

```text
hello rust
```

연습 포인트: `trim()`은 `&str`을 반환한다.

### 3. 첫 글자 출력하기

입력 문자열의 첫 번째 문자를 출력해라.

입력:

```text
rust
```

출력:

```text
r
```

연습 포인트: `chars().next()`는 `Option<char>`.

### 4. 빈 입력 처리하기

입력이 비어 있거나 공백뿐이면 `EMPTY`를 출력하고, 아니면 첫 글자를 출력해라.

입력:

```text
     
```

출력:

```text
EMPTY
```

연습 포인트: `trim().is_empty()`, `if let`, `match`.

### 5. wasd 입력 받기

한 글자를 입력받아서 방향을 출력해라.

입력:

```text
w
```

출력:

```text
UP
```

규칙:

```text
w -> UP
a -> LEFT
s -> DOWN
d -> RIGHT
그 외 -> INVALID
```

연습 포인트: `chars().next()`, `match`.

### 6. 대소문자 둘 다 처리하기

`w`, `W` 둘 다 `UP`으로 처리해라.

입력:

```text
A
```

출력:

```text
LEFT
```

연습 포인트: `to_ascii_uppercase()`.

### 7. 한 줄에서 정수 하나 파싱하기

입력받은 숫자에 1을 더해서 출력해라.

입력:

```text
41
```

출력:

```text
42
```

연습 포인트: `trim().parse::<i32>()`.

### 8. 숫자가 아니면 에러 출력하기

정수를 입력받고, 파싱 성공이면 `OK: 숫자`, 실패면 `INVALID NUMBER`를 출력해라.

입력:

```text
abc
```

출력:

```text
INVALID NUMBER
```

연습 포인트: `Result`, `match`.

### 9. 공백으로 나뉜 두 정수 더하기

한 줄에 들어온 두 정수의 합을 출력해라.

입력:

```text
3 5
```

출력:

```text
8
```

연습 포인트: `split_whitespace()`, `parse`.

### 10. 여러 정수 합 구하기

한 줄에 정수 여러 개가 들어온다. 전부 더해라.

입력:

```text
1 2 3 4 5
```

출력:

```text
15
```

연습 포인트: iterator, `map`, `sum`.

### 11. 여러 정수 중 파싱 실패 감지하기

한 줄에 토큰 여러 개가 들어온다. 전부 정수면 합을 출력하고, 하나라도 정수가 아니면 `INVALID`를 출력해라.

입력:

```text
1 2 hello 4
```

출력:

```text
INVALID
```

연습 포인트: `parse::<i32>()`, `Result` 누적 처리.

### 12. 문자열 길이 비교하기: bytes vs chars

입력 문자열에 대해 byte 길이와 char 개수를 출력해라.

입력:

```text
가나다
```

출력 예시:

```text
bytes: 9
chars: 3
```

연습 포인트: `s.len()`은 byte 길이, `s.chars().count()`는 문자 개수.

### 13. 각 문자 한 줄씩 출력하기

입력 문자열의 문자를 하나씩 출력해라.

입력:

```text
rust
```

출력:

```text
r
u
s
t
```

연습 포인트: `for c in s.trim().chars()`.

### 14. 각 바이트 출력하기

입력 문자열의 바이트 값을 출력해라.

입력:

```text
ABC
```

출력:

```text
65 66 67
```

연습 포인트: `bytes()`.

### 15. 한글 바이트 확인하기

입력 문자열의 각 byte를 출력해라.

입력:

```text
가
```

출력은 환경에 따라 숫자들이 나오지만, 보통 UTF-8 3바이트가 나와야 한다.

연습 포인트: 한글 한 글자는 `char` 1개지만 byte는 3개.

### 16. 문자열을 Vec<char>로 바꾸기

입력 문자열을 `Vec<char>`로 바꾼 뒤, 뒤집어서 출력해라.

입력:

```text
abcd
```

출력:

```text
dcba
```

연습 포인트: `collect::<Vec<char>>()`, `reverse()`.

### 17. 한글 포함 문자열 뒤집기

한글이 섞인 문자열을 문자 단위로 뒤집어라.

입력:

```text
가나ab
```

출력:

```text
ba나가
```

연습 포인트: byte 단위로 뒤집으면 터지는 이유 감 잡기.

### 18. 단어 개수 세기

한 줄에서 단어 개수를 세어라.

입력:

```text
hello   rust  world
```

출력:

```text
3
```

연습 포인트: `split_whitespace()`.

### 19. 쉼표로 split하기

쉼표로 구분된 문자열을 나눠서 한 줄씩 출력해라.

입력:

```text
apple,banana,cat
```

출력:

```text
apple
banana
cat
```

연습 포인트: `split(',')`.

### 20. 쉼표 split 후 공백 제거하기

쉼표로 구분된 문자열을 나누고, 각 항목의 앞뒤 공백을 제거해서 출력해라.

입력:

```text
apple, banana,   cat
```

출력:

```text
apple
banana
cat
```

연습 포인트: `split(',')`, `trim()` 조합.

### 21. 문자열 포함 여부 확인하기

입력 문자열이 `rust`를 포함하면 `YES`, 아니면 `NO`.

입력:

```text
I love rust
```

출력:

```text
YES
```

연습 포인트: `contains`.

### 22. 접두사/접미사 확인하기

입력 문자열이 `http://` 또는 `https://`로 시작하면 `URL`, 아니면 `NOT URL`.

입력:

```text
https://example.com
```

출력:

```text
URL
```

연습 포인트: `starts_with`.

### 23. 문자열 치환하기

입력 문자열에서 모든 `bad`를 `good`으로 바꿔 출력해라.

입력:

```text
bad apple is bad
```

출력:

```text
good apple is good
```

연습 포인트: `replace`.

### 24. String에 문자열 추가하기

처음에 빈 `String`을 만들고, 입력받은 단어 3개를 차례대로 붙여서 출력해라.

입력:

```text
ab
cd
ef
```

출력:

```text
abcdef
```

연습 포인트: `push_str`, `read_line` 반복.

### 25. String에 char 추가하기

입력 문자열의 첫 글자만 뽑아서 새 `String`에 추가하고 출력해라.

입력:

```text
rust
```

출력:

```text
r
```

연습 포인트: `push(char)`.

### 26. 소유권 확인: 함수에 &str 넘기기

`fn print_len(s: &str)` 함수를 만들고, 입력받은 `String`을 `print_len(&input)`으로 넘겨 길이를 출력해라.

입력:

```text
hello
```

출력:

```text
5
```

연습 포인트: `String`은 `&str`로 빌려줄 수 있다.

### 27. 소유권 확인: 함수에 String 넘기기

`fn consume(s: String)` 함수를 만들고, 입력받은 문자열을 넘긴 뒤, 넘긴 후에 원래 변수를 다시 출력하려고 해봐라.

목표: 컴파일 에러를 직접 보기.

연습 포인트: `String`을 값으로 넘기면 소유권이 이동한다.

### 28. 문자열을 숫자 벡터로 만들기

한 줄에 들어온 정수들을 `Vec<i32>`로 저장한 뒤 출력해라.

입력:

```text
10 20 30
```

출력:

```text
[10, 20, 30]
```

연습 포인트: `split_whitespace().map(...).collect::<Vec<_>>()`.

### 29. 2048용 입력 함수 만들기

`read_direction() -> Option<char>` 함수를 만들어라.

규칙:

```text
w/a/s/d 또는 W/A/S/D면 Some('W'), Some('A'), Some('S'), Some('D')
그 외면 None
빈 입력도 None
```

입력:

```text
s
```

출력:

```text
Some('S')
```

연습 포인트: `Option`, `match`, `to_ascii_uppercase`.

### 30. 미니 명령어 파서 만들기

한 줄 명령어를 입력받아 처리해라.

명령어:

```text
move w
move a
move s
move d
quit
```

출력 규칙:

```text
move w -> MOVE UP
move a -> MOVE LEFT
move s -> MOVE DOWN
move d -> MOVE RIGHT
quit -> QUIT
그 외 -> INVALID
```

입력:

```text
move d
```

출력:

```text
MOVE RIGHT
```

연습 포인트: `split_whitespace`, `Vec<&str>`, `match`.

