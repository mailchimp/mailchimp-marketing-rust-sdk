// Copyright © 2026 Intuit Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0

pub use crate::prelude::*;

/// There are four types of [campaigns](https://mailchimp.com/help/getting-started-with-campaigns/) you can create in Mailchimp. A/B Split campaigns have been deprecated and variate campaigns should be used instead.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateCampaignsRequestType {
    Regular,
    Plaintext,
    Absplit,
    Rss,
    Variate,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateCampaignsRequestType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Regular => serializer.serialize_str("regular"),
            Self::Plaintext => serializer.serialize_str("plaintext"),
            Self::Absplit => serializer.serialize_str("absplit"),
            Self::Rss => serializer.serialize_str("rss"),
            Self::Variate => serializer.serialize_str("variate"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateCampaignsRequestType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "regular" => Ok(Self::Regular),
            "plaintext" => Ok(Self::Plaintext),
            "absplit" => Ok(Self::Absplit),
            "rss" => Ok(Self::Rss),
            "variate" => Ok(Self::Variate),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateCampaignsRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Regular => write!(f, "regular"),
            Self::Plaintext => write!(f, "plaintext"),
            Self::Absplit => write!(f, "absplit"),
            Self::Rss => write!(f, "rss"),
            Self::Variate => write!(f, "variate"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
