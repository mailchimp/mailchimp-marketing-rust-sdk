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

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateAccountExportsRequestIncludeStagesItem {
    Audiences,
    Campaigns,
    Events,
    GalleryFiles,
    Reports,
    Templates,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateAccountExportsRequestIncludeStagesItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Audiences => serializer.serialize_str("audiences"),
            Self::Campaigns => serializer.serialize_str("campaigns"),
            Self::Events => serializer.serialize_str("events"),
            Self::GalleryFiles => serializer.serialize_str("gallery_files"),
            Self::Reports => serializer.serialize_str("reports"),
            Self::Templates => serializer.serialize_str("templates"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateAccountExportsRequestIncludeStagesItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "audiences" => Ok(Self::Audiences),
            "campaigns" => Ok(Self::Campaigns),
            "events" => Ok(Self::Events),
            "gallery_files" => Ok(Self::GalleryFiles),
            "reports" => Ok(Self::Reports),
            "templates" => Ok(Self::Templates),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateAccountExportsRequestIncludeStagesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Audiences => write!(f, "audiences"),
            Self::Campaigns => write!(f, "campaigns"),
            Self::Events => write!(f, "events"),
            Self::GalleryFiles => write!(f, "gallery_files"),
            Self::Reports => write!(f, "reports"),
            Self::Templates => write!(f, "templates"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
