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

/// The type of Automation workflow.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateAutomationsRequestTriggerSettingsWorkflowType {
    AbandonedBrowse,
    AbandonedCart,
    EmailFollowup,
    SingleWelcome,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateAutomationsRequestTriggerSettingsWorkflowType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AbandonedBrowse => serializer.serialize_str("abandonedBrowse"),
            Self::AbandonedCart => serializer.serialize_str("abandonedCart"),
            Self::EmailFollowup => serializer.serialize_str("emailFollowup"),
            Self::SingleWelcome => serializer.serialize_str("singleWelcome"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateAutomationsRequestTriggerSettingsWorkflowType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "abandonedBrowse" => Ok(Self::AbandonedBrowse),
            "abandonedCart" => Ok(Self::AbandonedCart),
            "emailFollowup" => Ok(Self::EmailFollowup),
            "singleWelcome" => Ok(Self::SingleWelcome),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateAutomationsRequestTriggerSettingsWorkflowType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AbandonedBrowse => write!(f, "abandonedBrowse"),
            Self::AbandonedCart => write!(f, "abandonedCart"),
            Self::EmailFollowup => write!(f, "emailFollowup"),
            Self::SingleWelcome => write!(f, "singleWelcome"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
