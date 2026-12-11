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

//! Prelude module for convenient imports
//!
//! This module re-exports the most commonly used types and traits.
//! Import it with: `use mailchimp_marketing::prelude::*;`

// Client and configuration
pub use crate::config::ClientConfig;
pub use crate::core::{HttpClient, RequestOptions};
pub use crate::error::{ApiError, BuildError};

// Main client and resource clients
pub use crate::api::*;

// Re-export commonly used external types
pub use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, Utc};
pub use futures::StreamExt;
pub use serde::{Deserialize, Serialize};
pub use serde_json::{json, Value};
pub use std::collections::{HashMap, HashSet};
pub use std::fmt;
