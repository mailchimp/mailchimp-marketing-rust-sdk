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

/// The type of question this is.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetSurveyResponsReportingResponseResultsItemQuestionType {
    PickOne,
    PickMany,
    Range,
    Text,
    Email,
    ContactInformation,
    Dropdown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetSurveyResponsReportingResponseResultsItemQuestionType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PickOne => serializer.serialize_str("pickOne"),
            Self::PickMany => serializer.serialize_str("pickMany"),
            Self::Range => serializer.serialize_str("range"),
            Self::Text => serializer.serialize_str("text"),
            Self::Email => serializer.serialize_str("email"),
            Self::ContactInformation => serializer.serialize_str("contactInformation"),
            Self::Dropdown => serializer.serialize_str("dropdown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetSurveyResponsReportingResponseResultsItemQuestionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pickOne" => Ok(Self::PickOne),
            "pickMany" => Ok(Self::PickMany),
            "range" => Ok(Self::Range),
            "text" => Ok(Self::Text),
            "email" => Ok(Self::Email),
            "contactInformation" => Ok(Self::ContactInformation),
            "dropdown" => Ok(Self::Dropdown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetSurveyResponsReportingResponseResultsItemQuestionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PickOne => write!(f, "pickOne"),
            Self::PickMany => write!(f, "pickMany"),
            Self::Range => write!(f, "range"),
            Self::Text => write!(f, "text"),
            Self::Email => write!(f, "email"),
            Self::ContactInformation => write!(f, "contactInformation"),
            Self::Dropdown => write!(f, "dropdown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
