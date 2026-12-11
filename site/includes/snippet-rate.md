```rust
use abgaben::{ConsumerGroup, Error, levies};

fn main() -> Result<(), Error> {
    for levy in levies(2027, ConsumerGroup::A)? {
        println!("{levy:#}");
        println!("  {}", levy.source.url);
    }
    Ok(())
}
```

```text
KWKG-Umlage: 0.451 ct/kWh (§ 12 EnFG, § 26 KWKG)
  https://www.netztransparenz.de/…/KWKG-Umlage-2027
Offshore-Netzumlage: 1.143 ct/kWh (§ 12 EnFG, § 17f EnWG)
  …
Aufschlag für besondere Netznutzung: 2.027 ct/kWh (§ 19 Abs. 2 StromNEV, …)
```
