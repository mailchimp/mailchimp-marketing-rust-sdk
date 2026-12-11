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

/// The contact's current status.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListSurveyQuestionAnswersReportingResponseAnswersItemContactStatus {
    Subscribed,
    Unsubscribed,
    NonSubscribed,
    Cleaned,
    Archived,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListSurveyQuestionAnswersReportingResponseAnswersItemContactStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Subscribed => serializer.serialize_str("Subscribed"),
            Self::Unsubscribed => serializer.serialize_str("Unsubscribed"),
            Self::NonSubscribed => serializer.serialize_str("Non-Subscribed"),
            Self::Cleaned => serializer.serialize_str("Cleaned"),
            Self::Archived => serializer.serialize_str("Archived"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListSurveyQuestionAnswersReportingResponseAnswersItemContactStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "Subscribed" => Ok(Self::Subscribed),
            "Unsubscribed" => Ok(Self::Unsubscribed),
            "Non-Subscribed" => Ok(Self::NonSubscribed),
            "Cleaned" => Ok(Self::Cleaned),
            "Archived" => Ok(Self::Archived),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListSurveyQuestionAnswersReportingResponseAnswersItemContactStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Subscribed => write!(f, "Subscribed"),
            Self::Unsubscribed => write!(f, "Unsubscribed"),
            Self::NonSubscribed => write!(f, "Non-Subscribed"),
            Self::Cleaned => write!(f, "Cleaned"),
            Self::Archived => write!(f, "Archived"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
