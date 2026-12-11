/// A heating fuel, as far as tax and CO₂ depend on it.
///
/// The figures come per unit the fuel is billed in: natural gas per kilowatt-hour of gross calorific value
/// (Brennwert), heating oil per litre, liquid gas per kilogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Fuel {
    /// Natural gas (Erdgas).
    #[doc(alias = "Erdgas")]
    NaturalGas,
    /// Light heating oil (Heizöl EL) with at most 50 mg/kg sulphur, the kind sold to households.
    #[doc(alias = "Heizöl")]
    HeatingOil,
    /// Liquid gas for heating (Flüssiggas): propane, butane.
    #[doc(alias = "Flüssiggas")]
    LiquidGas,
}
