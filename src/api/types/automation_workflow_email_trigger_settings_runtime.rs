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
pub struct AutomationWorkflowEmailTriggerSettingsRuntime {
    /// The days an Automation workflow can send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<Vec<AutomationWorkflowEmailTriggerSettingsRuntimeDaysItem>>,
    /// The hours an Automation workflow can send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<AutomationWorkflowEmailTriggerSettingsRuntimeHours>,
}

impl AutomationWorkflowEmailTriggerSettingsRuntime {
    pub fn builder() -> AutomationWorkflowEmailTriggerSettingsRuntimeBuilder {
        <AutomationWorkflowEmailTriggerSettingsRuntimeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEmailTriggerSettingsRuntimeBuilder {
    days: Option<Vec<AutomationWorkflowEmailTriggerSettingsRuntimeDaysItem>>,
    hours: Option<AutomationWorkflowEmailTriggerSettingsRuntimeHours>,
}

impl AutomationWorkflowEmailTriggerSettingsRuntimeBuilder {
    pub fn days(
        mut self,
        value: Vec<AutomationWorkflowEmailTriggerSettingsRuntimeDaysItem>,
    ) -> Self {
        self.days = Some(value);
        self
    }

    pub fn hours(mut self, value: AutomationWorkflowEmailTriggerSettingsRuntimeHours) -> Self {
        self.hours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEmailTriggerSettingsRuntime`].
    pub fn build(self) -> Result<AutomationWorkflowEmailTriggerSettingsRuntime, BuildError> {
        Ok(AutomationWorkflowEmailTriggerSettingsRuntime {
            days: self.days,
            hours: self.hours,
        })
    }
}
