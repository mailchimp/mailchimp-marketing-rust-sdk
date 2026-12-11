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

/// The action that triggers the delay of an automation emails.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateEmailAutomationsRequestDelayAction {
    Signup,
    EcommAbandonedBrowse,
    EcommAbandonedCart,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateEmailAutomationsRequestDelayAction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Signup => serializer.serialize_str("signup"),
            Self::EcommAbandonedBrowse => serializer.serialize_str("ecomm_abandoned_browse"),
            Self::EcommAbandonedCart => serializer.serialize_str("ecomm_abandoned_cart"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateEmailAutomationsRequestDelayAction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "signup" => Ok(Self::Signup),
            "ecomm_abandoned_browse" => Ok(Self::EcommAbandonedBrowse),
            "ecomm_abandoned_cart" => Ok(Self::EcommAbandonedCart),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateEmailAutomationsRequestDelayAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signup => write!(f, "signup"),
            Self::EcommAbandonedBrowse => write!(f, "ecomm_abandoned_browse"),
            Self::EcommAbandonedCart => write!(f, "ecomm_abandoned_cart"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
