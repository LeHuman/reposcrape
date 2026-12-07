use time::{format_description::well_known::Rfc3339, OffsetDateTime};

pub type EpochType = u128;

pub struct Epoch;

// TODO: Is all this casting with epoch fine?
impl Epoch {
    pub fn to_rfc3339(epoch: EpochType) -> Option<String> {
        let datetime =
            OffsetDateTime::from_unix_timestamp_nanos((epoch as i128) * 1_000_000).ok()?;
        datetime.format(&Rfc3339).ok()
    }

    pub fn from_rfc3339(date_str: &str) -> Result<EpochType, time::error::Parse> {
        let datetime = OffsetDateTime::parse(date_str, &Rfc3339)?;
        Ok((datetime.unix_timestamp_nanos() / 1_000_000) as EpochType)
    }

    pub fn get_local() -> EpochType {
        std::time::UNIX_EPOCH
            .elapsed()
            .expect("Failed to get epoch time")
            .as_millis()
    }

    pub fn to_string(epoch: EpochType) -> String {
        Epoch::to_rfc3339(epoch).unwrap_or("INVALID_DATE".to_string())
    }
}
