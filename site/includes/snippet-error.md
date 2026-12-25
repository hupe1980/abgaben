```rust
use abgaben::{Error, chp_levy};

let error = chp_levy(2028).unwrap_err();
let Error::NoData { last, due, .. } = error else { panic!() };
assert_eq!(last, 2027);
assert_eq!(due.unwrap().to_string(), "2027-10-25");
println!("{error}");
```

```text
no CHP levy for 2028: this version holds 2023 to 2027;
the operators publish a year by 25 October of the year before
```
