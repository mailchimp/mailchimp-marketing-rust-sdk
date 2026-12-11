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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum BatchCompletedAt {
    DateTime(#[serde(with = "crate::core::flexible_datetime::offset")] DateTime<FixedOffset>),

    BatchCompletedAtOne(BatchCompletedAtOne),
}

impl BatchCompletedAt {
    pub fn is_date_time(&self) -> bool {
        matches!(self, Self::DateTime(_))
    }

    pub fn is_batch_completed_at_one(&self) -> bool {
        matches!(self, Self::BatchCompletedAtOne(_))
    }

    pub fn as_date_time(&self) -> Option<&DateTime<FixedOffset>> {
        match self {
            Self::DateTime(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_date_time(self) -> Option<DateTime<FixedOffset>> {
        match self {
            Self::DateTime(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_batch_completed_at_one(&self) -> Option<&BatchCompletedAtOne> {
        match self {
            Self::BatchCompletedAtOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_batch_completed_at_one(self) -> Option<BatchCompletedAtOne> {
        match self {
            Self::BatchCompletedAtOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BatchCompletedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DateTime(value) => write!(f, "{}", value),
            Self::BatchCompletedAtOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
