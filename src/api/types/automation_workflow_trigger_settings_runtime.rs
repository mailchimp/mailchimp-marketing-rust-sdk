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

/// A workflow's runtime settings for an Automation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowTriggerSettingsRuntime {
    /// The days an Automation workflow can send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<Vec<AutomationWorkflowTriggerSettingsRuntimeDaysItem>>,
    /// The hours an Automation workflow can send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<AutomationWorkflowTriggerSettingsRuntimeHours>,
}

impl AutomationWorkflowTriggerSettingsRuntime {
    pub fn builder() -> AutomationWorkflowTriggerSettingsRuntimeBuilder {
        <AutomationWorkflowTriggerSettingsRuntimeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowTriggerSettingsRuntimeBuilder {
    days: Option<Vec<AutomationWorkflowTriggerSettingsRuntimeDaysItem>>,
    hours: Option<AutomationWorkflowTriggerSettingsRuntimeHours>,
}

impl AutomationWorkflowTriggerSettingsRuntimeBuilder {
    pub fn days(mut self, value: Vec<AutomationWorkflowTriggerSettingsRuntimeDaysItem>) -> Self {
        self.days = Some(value);
        self
    }

    pub fn hours(mut self, value: AutomationWorkflowTriggerSettingsRuntimeHours) -> Self {
        self.hours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowTriggerSettingsRuntime`].
    pub fn build(self) -> Result<AutomationWorkflowTriggerSettingsRuntime, BuildError> {
        Ok(AutomationWorkflowTriggerSettingsRuntime {
            days: self.days,
            hours: self.hours,
        })
    }
}
