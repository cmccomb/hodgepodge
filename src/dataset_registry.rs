// The library metadata and the Markdown index enumerate the same types.
macro_rules! dataset_registry {
    ($render:ident) => {
        $render! {
            colors: "Colors" { ROYGBIV, CMYK, RGB, CSS }
            science: "Science" {
                Unit, TaxonomicRank, PrefixLarge, PrefixSmall, SiPrefix, SiBaseQuantity,
                SiBaseUnit, SiDerivedUnit, Planet, Element
            }
            geometry: "Geometry" { PlatonicSolid }
            geography: "Geography" {
                Direction, Continent, Ocean, EU, States, CanadianProvince, Country, IsoCountry
            }
            time: "Time and calendars" { Day, Month, Season, Hemisphere, Quarter }
            games: "Games" { Suit, Rank, DiceFace, ChessPiece, CoinSide, RockPaperScissors, RoundOutcome }
            misc: "Miscellaneous" { BetterThanRust, Medal, Ordinal }
            biology: "Biology" { DnaBase, RnaBase, AminoAcid, Codon }
            anatomy: "Anatomy" { BodySide, SkeletalDivision, BoneRegion, Bone, Muscle, MuscleRegion }
            ecology: "Ecology" { Biome }
            geology: "Geology" {
                RockClass, Rock, EarthLayer, AtmosphereLayer, GeologicEon, GeologicEra,
                GeologicPeriod, GeologicEpoch
            }
            literature: "Literature" { InfernoCircle }
            taxonomy: "Animal taxonomy (`taxonomy` feature)" { #[cfg(feature = "taxonomy")] Species }
        }
    };
}

pub(crate) use dataset_registry;
