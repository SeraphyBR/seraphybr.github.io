use jiff::{Timestamp, fmt::strtime::BrokenDownTime};
use serde::{Deserialize, Deserializer};

fn deserialize_post_date<'de, D>(deserializer: D) -> Result<Timestamp, D::Error>
where
  D: Deserializer<'de>,
{
  let s = String::deserialize(deserializer)?;
  s.parse::<Timestamp>()
    .or_else(|_| BrokenDownTime::parse("%Y-%m-%d %H:%M:%S %z", &s).and_then(|tm| tm.to_timestamp()))
    .map_err(serde::de::Error::custom)
}

#[derive(Deserialize, Debug, Clone)]
pub struct PostMetadata {
  pub title: String,
  #[serde(deserialize_with = "deserialize_post_date")]
  pub date: Timestamp,

  pub front_image: Option<String>,
  pub front_color: Option<String>,

  #[serde(default)]
  pub brief: String,

  #[serde(default)]
  pub project: bool,
}

#[derive(Debug, Clone)]
pub struct PostData {
  pub path: String,
  pub metadata: PostMetadata,
  pub content: String,
}
