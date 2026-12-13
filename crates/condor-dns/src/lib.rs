//! DNS wire format for the local filter: read one query, write the blocking answer.
//! Nothing here allocates or panics, whatever the input.

mod error;
mod name;
mod query;
mod response;

pub use error::DnsError;
pub use name::Name;
pub use query::Query;
