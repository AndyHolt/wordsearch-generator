use core::fmt;
use serde::{Deserialize, Serialize};
use std::num::ParseIntError;
use wasm_bindgen::prelude::*;
use wordsearch_core::{
    Cell, CellKind, Direction, MAX_GRID_DIMENSION, Wordsearch, grid::GridSizeError,
    wordsearch::GenerateError,
};

#[derive(Deserialize)]
struct Request {
    words: Vec<String>,
    directions: Vec<String>,
    width: f64,
    height: f64,
    seed: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
struct CellOutput {
    letter: String,
    kind: &'static str,
}

#[derive(Serialize)]
struct Puzzle<'a> {
    width: usize,
    height: usize,
    cells: Vec<CellOutput>,
    words: &'a [String],
    seed: &'a str,
}

#[wasm_bindgen]
pub fn generate(request: JsValue) -> Result<JsValue, JsValue> {
    let request: Request = serde_wasm_bindgen::from_value(request)?;

    let width = checked_dimension(request.width).map_err(|error| {
        ApiError::from(InputError::Dimension {
            field: "width",
            value: request.width,
            source: error,
        })
        .to_js_value()
    })?;
    let height = checked_dimension(request.height).map_err(|error| {
        ApiError::from(InputError::Dimension {
            field: "height",
            value: request.height,
            source: error,
        })
        .to_js_value()
    })?;

    let seed: u64 = request
        .seed
        .parse()
        .map_err(|error| ApiError::from(InputError::Seed { source: error }).to_js_value())?;

    let directions = checked_directions(request.directions)
        .map_err(|error| ApiError::from(InputError::Direction { source: error }).to_js_value())?;

    let wordsearch = Wordsearch::new(request.words, directions, width, height, seed)
        .map_err(|error| ApiError::from(error).to_js_value())?;

    let cells: Vec<CellOutput> = wordsearch.cells().map(parse_cell).collect();

    let puzzle = Puzzle {
        width,
        height,
        cells,
        words: wordsearch.words(),
        seed: &request.seed,
    };

    Ok(serde_wasm_bindgen::to_value(&puzzle)?)
}

#[derive(Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
enum ApiError {
    InvalidInput {
        field: &'static str,
        reason: &'static str,
    },
    GridSizeZero,
    GridSizeLimitExceeded,
    NoSolution,
    NoWords,
    NoDirections,
    WordTooLong {
        word: String,
    },
    WordContainsNoUsableCharacters {
        word: String,
    },
    DuplicateWord {
        word: String,
    },
}

impl From<InputError> for ApiError {
    fn from(error: InputError) -> Self {
        match error {
            InputError::Dimension { field, source, .. } => ApiError::InvalidInput {
                field,
                reason: match source {
                    DimensionError::NotFinite => "not_finite",
                    DimensionError::NotWhole => "not_whole",
                    DimensionError::OutOfRange => "out_of_range",
                },
            },
            InputError::Seed { .. } => ApiError::InvalidInput {
                field: "seed",
                reason: "invalid_integer",
            },
            InputError::Direction { .. } => ApiError::InvalidInput {
                field: "directions",
                reason: "unknown_direction",
            },
        }
    }
}

impl From<GenerateError> for ApiError {
    fn from(error: GenerateError) -> Self {
        match error {
            GenerateError::InvalidGridSize(grid_size_error) => match grid_size_error {
                GridSizeError::ZeroDimension { .. } => ApiError::GridSizeZero,
                GridSizeError::DimensionTooLarge { .. } => ApiError::GridSizeLimitExceeded,
            },
            GenerateError::CouldNotFitWords(..) => ApiError::NoSolution,
            GenerateError::NoWords => ApiError::NoWords,
            GenerateError::NoDirections => ApiError::NoDirections,
            GenerateError::WordTooLong { word } => ApiError::WordTooLong { word },
            GenerateError::WordContainsNoUsableCharacters { word } => {
                ApiError::WordContainsNoUsableCharacters { word }
            }
            GenerateError::DuplicateWord { word } => ApiError::DuplicateWord { word },
        }
    }
}

impl ApiError {
    fn to_js_value(&self) -> JsValue {
        serde_wasm_bindgen::to_value(self)
            .unwrap_or_else(|_| js_sys::Error::new("could not serialise error").into())
    }
}

#[derive(Debug, PartialEq)]
enum InputError {
    Dimension {
        field: &'static str,
        value: f64,
        source: DimensionError,
    },
    Seed {
        source: ParseIntError,
    },
    Direction {
        source: DirectionError,
    },
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dimension {
                field,
                value,
                source,
            } => write!(f, "invalid input for {field}: {value}, {source}"),
            Self::Seed { source } => write!(f, "invalid seed: {source}"),
            Self::Direction { source } => write!(f, "{source}"),
        }
    }
}

impl std::error::Error for InputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Dimension {
                field: _,
                value: _,
                source,
            } => Some(source),
            Self::Seed { source } => Some(source),
            Self::Direction { source } => Some(source),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum DimensionError {
    NotFinite,
    NotWhole,
    OutOfRange,
}

impl fmt::Display for DimensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFinite => write!(f, "dimension must be a finite number"),
            Self::NotWhole => write!(f, "dimension must be a whole number"),
            Self::OutOfRange => write!(f, "dimension must be between 1 and {MAX_GRID_DIMENSION}"),
        }
    }
}

impl std::error::Error for DimensionError {}

fn checked_dimension(value: f64) -> Result<usize, DimensionError> {
    if !value.is_finite() {
        return Err(DimensionError::NotFinite);
    }
    if value.fract() != 0.0 {
        return Err(DimensionError::NotWhole);
    }
    if !(1.0..=(MAX_GRID_DIMENSION as f64)).contains(&value) {
        return Err(DimensionError::OutOfRange);
    }
    Ok(value as usize)
}

#[derive(Debug, PartialEq, Eq)]
struct DirectionError {
    direction: String,
}

impl std::fmt::Display for DirectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let direction = &self.direction;
        write!(f, "invalid direction: {direction}")
    }
}

impl std::error::Error for DirectionError {}

fn checked_directions(directions: Vec<String>) -> Result<Vec<Direction>, DirectionError> {
    directions
        .iter()
        .map(|direction| parse_direction(direction))
        .collect::<Result<_, _>>()
}

fn parse_direction(direction: &str) -> Result<Direction, DirectionError> {
    match direction {
        "right" => Ok(Direction::Right),
        "down" => Ok(Direction::Down),
        "up" => Ok(Direction::Up),
        "left" => Ok(Direction::Left),
        "right-down" => Ok(Direction::RightDown),
        "right-up" => Ok(Direction::RightUp),
        "left-down" => Ok(Direction::LeftDown),
        "left-up" => Ok(Direction::LeftUp),
        _ => Err(DirectionError {
            direction: direction.to_string(),
        }),
    }
}

fn parse_cell(cell: Cell) -> CellOutput {
    let letter = cell.letter();

    let kind = cell.kind();
    let kind_string = match kind {
        CellKind::Word => "word",
        CellKind::Filler => "filler",
    };
    CellOutput {
        letter: letter.to_string(),
        kind: kind_string,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_dimension_handles_valid_dimension() {
        let input: f64 = 5.0;
        let output: usize = 5;
        assert_eq!(checked_dimension(input), Ok(output));
    }

    #[test]
    fn checked_dimension_errors_for_non_finite() {
        assert_eq!(checked_dimension(f64::NAN), Err(DimensionError::NotFinite));
    }

    #[test]
    fn checked_dimension_errors_for_non_whole_number() {
        assert_eq!(checked_dimension(3.5), Err(DimensionError::NotWhole));
    }

    #[test]
    fn checked_dimension_errors_for_negative_value() {
        assert_eq!(checked_dimension(-1.0), Err(DimensionError::OutOfRange));
    }

    #[test]
    fn checked_dimension_errors_for_zero_value() {
        assert_eq!(checked_dimension(0.0), Err(DimensionError::OutOfRange));
    }

    #[test]
    fn checked_dimension_errors_for_too_large_value() {
        let input = (MAX_GRID_DIMENSION as f64) + 1.0;
        assert_eq!(checked_dimension(input), Err(DimensionError::OutOfRange));
    }

    #[test]
    fn checked_dimension_passes_lowest_valid_value() {
        assert_eq!(checked_dimension(1.0), Ok(1));
    }

    #[test]
    fn checked_dimension_passes_max_grid_dimension() {
        assert_eq!(
            checked_dimension(MAX_GRID_DIMENSION as f64),
            Ok(MAX_GRID_DIMENSION)
        );
    }

    #[test]
    fn parse_supported_directions() {
        let cases = [
            ("right", Direction::Right),
            ("down", Direction::Down),
            ("up", Direction::Up),
            ("left", Direction::Left),
            ("right-down", Direction::RightDown),
            ("right-up", Direction::RightUp),
            ("left-down", Direction::LeftDown),
            ("left-up", Direction::LeftUp),
        ];

        for (input, expected) in cases {
            assert_eq!(parse_direction(input), Ok(expected), "input: {input:?}");
        }
    }

    #[test]
    fn rejects_invalid_directions() {
        let cases = ["sideways", "foobar", "Right", "RIGHT", "rightDown"];

        for input in cases {
            assert_eq!(
                parse_direction(input),
                Err(DirectionError {
                    direction: input.to_string()
                })
            );
        }
    }

    #[test]
    fn checked_directions_passes_valid_directions() {
        let input: Vec<String> = vec![
            "right".to_string(),
            "right-down".to_string(),
            "left-up".to_string(),
        ];

        let expected = vec![Direction::Right, Direction::RightDown, Direction::LeftUp];

        assert_eq!(checked_directions(input), Ok(expected));
    }

    #[test]
    fn rejects_invalid_directions_in_list() {
        let input: Vec<String> = vec![
            "right".to_string(),
            "right-down".to_string(),
            "sideways".to_string(),
            "left-up".to_string(),
        ];

        assert_eq!(
            checked_directions(input),
            Err(DirectionError {
                direction: "sideways".to_string()
            })
        );
    }

    #[test]
    fn parses_cells_to_output_format() {
        let cases = [
            (
                Cell::new('a', CellKind::Word),
                CellOutput {
                    letter: "a".to_string(),
                    kind: "word",
                },
            ),
            (
                Cell::new('b', CellKind::Filler),
                CellOutput {
                    letter: "b".to_string(),
                    kind: "filler",
                },
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(parse_cell(input), expected);
        }
    }
}
