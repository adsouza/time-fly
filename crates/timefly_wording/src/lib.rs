//! The words that towns show, and which of them a place and year has: shop names and what the shops
//! sell, street and highway signs, book covers, newspapers and ads. Pure data and lookups, with no
//! engine. The language that a place's signs are in is a rule of the core's
//! (`timefly_core::settlement::city::sign_language`).

pub mod ads;
pub mod books;
pub mod newspapers;
pub mod shopfronts;
pub mod street_signs;
