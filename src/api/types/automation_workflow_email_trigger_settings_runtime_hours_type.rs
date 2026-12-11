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

/// When to send the Automation email.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AutomationWorkflowEmailTriggerSettingsRuntimeHoursType {
    SendAsap,
    SendBetween,
    SendAt,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AutomationWorkflowEmailTriggerSettingsRuntimeHoursType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SendAsap => serializer.serialize_str("send_asap"),
            Self::SendBetween => serializer.serialize_str("send_between"),
            Self::SendAt => serializer.serialize_str("send_at"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AutomationWorkflowEmailTriggerSettingsRuntimeHoursType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "send_asap" => Ok(Self::SendAsap),
            "send_between" => Ok(Self::SendBetween),
            "send_at" => Ok(Self::SendAt),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AutomationWorkflowEmailTriggerSettingsRuntimeHoursType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SendAsap => write!(f, "send_asap"),
            Self::SendBetween => write!(f, "send_between"),
            Self::SendAt => write!(f, "send_at"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
