use std::fmt;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::{
    election::{ElectionWithPoliticalGroups, PGNumber},
    field_path::FieldPath,
};

#[derive(Serialize, Deserialize, ToSchema, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
#[must_use = "The validation results may contain error information."]
pub struct ValidationResults {
    pub errors: Vec<ValidationResult>,
    pub warnings: Vec<ValidationResult>,
}

impl ValidationResults {
    pub fn append(&mut self, other: &mut Self) {
        self.errors.append(&mut other.errors);
        self.warnings.append(&mut other.warnings);
    }

    /// essentially a variant of append, that consumes the source result
    pub fn join(&mut self, mut other: Self) -> &Self {
        self.append(&mut other);
        self
    }

    /// essentially a variant of append, that consumes the source result
    pub fn merge(mut self, mut other: Self) -> Self {
        self.append(&mut other);
        self
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
}

#[derive(Serialize, Deserialize, ToSchema, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ValidationResult {
    pub fields: Vec<String>,
    pub code: ValidationResultCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub context: Option<ValidationResultContext>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ValidationResultContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false, value_type = u32)]
    pub political_group_number: Option<PGNumber>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub enum ValidationResultCode {
    /// GSB CSO: 'Extra onderzoek B1-1': de eerste vraag is niet beantwoord
    F101,
    /// GSB CSO: 'Extra onderzoek B1-1': 'extra onderzoek gedaan' = 'ja' en de tweede vraag is niet beantwoord
    F102,
    /// GSB CSO: 'Extra onderzoek B1-1': 'extra onderzoek gedaan' = 'nee' en de tweede vraag is beantwoord
    F103,
    /// GSB CSO: 'Extra onderzoek B1-1': meerdere antwoorden op 1 van de vragen
    F104,
    /// GSB CSO: 'Verschillen met telresultaten van het stembureau': één of beide vragen zijn niet beantwoord
    F111,
    /// GSB CSO: 'Verschillen met telresultaten van het stembureau': meerdere antwoorden per vraag
    F112,

    /// GSB DSO: 'Over het proces-verbaal': Niet alle vragen bij 'Over het proces-verbaal' zijn beantwoord
    F121,
    /// GSB DSO: 'Over het proces-verbaal': Ongeldige combinatie van antwoorden: wel corrigendum, geen inlegvel
    F122,
    /// GSB DSO: 'Controles en correcties': Op eigen initiatief': 'controles en correcties aanwezig' = 'ja' EN één of beide vragen niet beantwoord
    F131,
    /// GSB DSO: 'Controles en correcties': Op eigen initiatief': 'controles en correcties aanwezig' = 'ja' EN 'gecorrigeerde telresultaten' = 'nee' EN 'Over het proces-verbaal: Is er een corrigendum?' = 'ja'
    F132,
    /// GSB DSO: 'Controles en correcties': Op eigen initiatief': 'controles en correcties aanwezig' = 'ja' EN 'gecorrigeerde telresultaten' = 'ja' EN 'Over het proces-verbaal: Is er een corrigendum?' = 'nee'
    F133,
    /// GSB DSO: 'Controles en correcties': Op eigen initiatief': 'controles en correcties aanwezig' = 'ja' EN meer dan 1 antwoord op vraag 'zijn er gecorrigeerde telresultaten'
    F134,
    /// GSB DSO: 'Controles en correcties': Op verzoek van het centraal stembureau': 'controles en correcties aanwezig' = 'ja' EN ongeldig antwoord in eerste zitting (vraag is ingevuld)
    F135,

    /// GSB CSO, GSB DSO, HSB, CSB: 'Aantal kiezers en stemmen': stempassen + volmachten + kiezerspassen <> totaal toegelaten kiezers
    F201,
    /// GSB CSO, GSB DSO, HSB, CSB: 'Aantal kiezers en stemmen': (Als F.204 niet getoond wordt) E.1 t/m E.n tellen niet op naar E
    F202,
    /// GSB CSO, GSB DSO, HSB, CSB: 'Aantal kiezers en stemmen': (Als F.204 niet getoond wordt) stemmen op kandidaten + blanco stemmen + ongeldige stemmen <> totaal aantal uitgebrachte stemmen
    F203,
    /// GSB CSO, GSB DSO, HSB, CSB: 'Aantal kiezers en stemmen': De som van lijsttotalen (E.1 t/m E.n) is groter dan 0 en E = leeg of 0
    F204,

    /// GSB CSO, GSB DSO: "Vergelijk D&H": (Als checkbox D=H is aangevinkt) D<>H
    F301,
    /// GSB CSO, GSB DSO: "Vergelijk D&H": (Als checkbox H>D is aangevinkt) H<=D
    F302,
    /// GSB CSO, GSB DSO: "Vergelijk D&H": (Als checkbox H<D is aangevinkt) H>=D
    F303,
    /// GSB CSO, GSB DSO: "Vergelijk D&H": Meerdere aangevinkt of geen enkele aangevinkt  
    F304,
    /// GSB CSO, GSB DSO: (Als D = H) I en/of J zijn ingevuld
    F305,
    /// GSB CSO, GSB DSO: (Als H > D) I <> H - D
    F306,
    /// GSB CSO, GSB DSO: (Als H > D) J is ingevuld
    F307,
    /// GSB CSO, GSB DSO: (Als H < D) J <> D - H
    F308,
    /// GSB CSO, GSB DSO: (Als H < D) I is ingevuld
    F309,
    /// GSB CSO, GSB DSO: (Als D <> H) Verklaring voor verschil niks aangevinkt of zowel 'ja' als 'nee' aangevinkt
    F310,
    /// GSB DSO: 2.3.2 Verklaring voor verschil = nee en 'vanwege een onverklaard verschil' in stap 'controles en correcties' is niet aangevinkt
    F311,
    /// HSB, CSB: totaal aantal kiezers <> totaal aantal uitgebrachte stemmen - meer getelde stemmen + minder getelde stemmen
    F312,
    /// GSB CSO, GSB DSO: (Als D = H) Verklaring voor verschil 'ja' en/of 'nee' aangevinkt
    F313,

    /// GSB CSO, GSB DSO, HSB, CSB: 'Kandidaten en lijsttotalen': Er zijn (stemmen op kandidaten of het lijsttotaal van corresponderende E.x is groter dan 0) en het totaal aantal stemmen op een lijst = leeg of 0
    F401,
    /// GSB CSO, GSB DSO, HSB, CSB: 'Kandidaten en lijsttotalen': (Als F.401 niet getoond wordt) Totaal aantal stemmen op een lijst <> som van aantal stemmen op de kandidaten van die lijst
    F402,
    /// GSB CSO, GSB DSO, HSB, CSB: 'Kandidaten en lijsttotalen': (Als F.401 niet getoond wordt) Totaal aantal stemmen op een lijst komt niet overeen met het lijsttotaal van corresponderende E.x
    F403,

    /// GSB CSO, GSB DSO, HSB, CSB: (Bij tweede invoer) Niet alle ingevoerde waardes van de tweede invoer zijn gelijk aan die van de eerste invoer
    W001,
    /// GSB CSO, GSB DSO, HSB, CSB: (Bij verschil met andere invoer) Een coördinator heeft beide invoeren vergeleken, en aangegeven dat in deze invoer fouten zijn gemaakt
    /// This warning is triggered in the frontend, not in the backend.
    W002,
    /// GSB CSO, GSB DSO: 'Aantal kiezers en stemmen': Aantal blanco stemmen is groter dan of gelijk aan 3% van het totaal aantal uitgebrachte stemmen
    W201,
    /// GSB CSO, GSB DSO: 'Aantal kiezers en stemmen': Aantal ongeldige stemmen is groter dan of gelijk aan 3% van het totaal aantal uitgebrachte stemmen
    W202,
    /// GSB CSO, GSB DSO: 'Aantal kiezers en stemmen': Verschil tussen totaal aantal toegelaten kiezers en totaal aantal uitgebrachte stemmen is groter dan of gelijk aan 2% en groter dan of gelijk aan 15
    W203,
    /// GSB CSO, GSB DSO, HSB, CSB: 'Aantal kiezers en stemmen': Totaal aantal uitgebrachte stemmen leeg of 0
    W204,
    /// HSB, CSB: 'Aantal kiezers en stemmen': Aantal kiesgerechtigden = leeg of 0
    W205,
    /// HSB, CSB: 'Aantal kiezers en stemmen': (Als W.205 niet getoond wordt) Aantal kiesgerechtigden is kleiner dan aantal stempassen
    W206,
}

#[derive(Debug, Eq, PartialEq)]
pub struct DataError {
    pub message: &'static str,
}

impl DataError {
    pub fn new(message: &'static str) -> Self {
        Self { message }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Data error: {}", self.message)
    }
}

pub trait Validate {
    fn validate(
        &self,
        election: &ElectionWithPoliticalGroups,
        path: &FieldPath,
    ) -> Result<ValidationResults, DataError>;
}

pub trait ValidateRoot: Validate {
    fn start_validate(
        &self,
        election: &ElectionWithPoliticalGroups,
    ) -> Result<ValidationResults, DataError> {
        let mut validation_results = self.validate(election, &"data".into())?;
        validation_results.errors.sort_by_key(|a| a.code);
        validation_results.warnings.sort_by_key(|a| a.code);
        Ok(validation_results)
    }
}

#[cfg(test)]
mod tests {
    use test_log::test;

    use super::*;

    /// Tests that ValidationResults can be appended together, combining errors and warnings.
    #[test]
    fn test_validation_result_append() {
        let mut result1 = ValidationResults {
            errors: vec![ValidationResult {
                fields: vec!["field1".to_string()],
                code: ValidationResultCode::F201,
                context: None,
            }],
            warnings: vec![],
        };

        let mut result2 = ValidationResults {
            errors: vec![ValidationResult {
                fields: vec!["field2".to_string()],
                code: ValidationResultCode::F203,
                context: None,
            }],
            warnings: vec![],
        };

        result1.append(&mut result2);

        // appending should combine the errors and warnings
        assert_eq!(result1.errors.len(), 2);
        assert_eq!(result1.warnings.len(), 0);
    }

    /// Tests the has_errors() and has_warnings() helper methods on ValidationResults.
    #[test]
    fn test_has_errors_has_warnings_methods() {
        let result1 = ValidationResults {
            errors: vec![ValidationResult {
                fields: vec!["field1".to_string()],
                code: ValidationResultCode::F201,
                context: None,
            }],
            warnings: vec![
                ValidationResult {
                    fields: vec!["field1".to_string()],
                    code: ValidationResultCode::W001,
                    context: None,
                },
                ValidationResult {
                    fields: vec!["field1".to_string()],
                    code: ValidationResultCode::W201,
                    context: None,
                },
            ],
        };

        assert!(result1.has_warnings());
        assert!(result1.has_errors());

        let result2 = ValidationResults {
            errors: vec![],
            warnings: vec![],
        };

        assert!(!result2.has_warnings());
        assert!(!result2.has_errors());
    }
}
