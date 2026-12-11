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

/// Which campaign resend shortcut was used.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CampaignsResendShortcutUsageShortcutCampaignsItemShortcutType {
    NonOpeners,
    NewSubscribers,
    NonClickers,
    NonPurchasers,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CampaignsResendShortcutUsageShortcutCampaignsItemShortcutType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NonOpeners => serializer.serialize_str("non_openers"),
            Self::NewSubscribers => serializer.serialize_str("new_subscribers"),
            Self::NonClickers => serializer.serialize_str("non_clickers"),
            Self::NonPurchasers => serializer.serialize_str("non_purchasers"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CampaignsResendShortcutUsageShortcutCampaignsItemShortcutType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "non_openers" => Ok(Self::NonOpeners),
            "new_subscribers" => Ok(Self::NewSubscribers),
            "non_clickers" => Ok(Self::NonClickers),
            "non_purchasers" => Ok(Self::NonPurchasers),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CampaignsResendShortcutUsageShortcutCampaignsItemShortcutType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonOpeners => write!(f, "non_openers"),
            Self::NewSubscribers => write!(f, "new_subscribers"),
            Self::NonClickers => write!(f, "non_clickers"),
            Self::NonPurchasers => write!(f, "non_purchasers"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
