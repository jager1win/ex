### run from examples  
```cargo run --example ex_from_book```

### run from scripts. need installed crate rust-script  
```rust-script scripts/dir_list ~/```  

### using the fn main(){} function is optional  
using the -e/--expr option, the Rust expression can be calculated  
```rust-script -e '1+2'```  

directly, and dependencies (if any) are added using -d/--dep  
```rust-script --dep time=0.1.38 -e "time::now().rfc822z().to_string()"```

### not running - leptos/, only code

### run & build binary from src/bin
- build: ```cargo build --bin parallels --release```
- only run: ```cargo run --bin parallel "whoami" "ls"```

src/bin/parallel - run parallel processes with linux commands & kill after using Ctrl+C
src/bin/check_css - compare 2 files and find unused & undefined classes
