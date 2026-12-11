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
pub enum CreateStorePromoRuleEcommerceRequestEndsAt {
    CreateStorePromoRuleEcommerceRequestEndsAtZero(CreateStorePromoRuleEcommerceRequestEndsAtZero),

    CreateStorePromoRuleEcommerceRequestEndsAtOne(CreateStorePromoRuleEcommerceRequestEndsAtOne),
}

impl CreateStorePromoRuleEcommerceRequestEndsAt {
    pub fn is_create_store_promo_rule_ecommerce_request_ends_at_zero(&self) -> bool {
        matches!(
            self,
            Self::CreateStorePromoRuleEcommerceRequestEndsAtZero(_)
        )
    }

    pub fn is_create_store_promo_rule_ecommerce_request_ends_at_one(&self) -> bool {
        matches!(self, Self::CreateStorePromoRuleEcommerceRequestEndsAtOne(_))
    }

    pub fn as_create_store_promo_rule_ecommerce_request_ends_at_zero(
        &self,
    ) -> Option<&CreateStorePromoRuleEcommerceRequestEndsAtZero> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestEndsAtZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_store_promo_rule_ecommerce_request_ends_at_zero(
        self,
    ) -> Option<CreateStorePromoRuleEcommerceRequestEndsAtZero> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestEndsAtZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_create_store_promo_rule_ecommerce_request_ends_at_one(
        &self,
    ) -> Option<&CreateStorePromoRuleEcommerceRequestEndsAtOne> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestEndsAtOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_store_promo_rule_ecommerce_request_ends_at_one(
        self,
    ) -> Option<CreateStorePromoRuleEcommerceRequestEndsAtOne> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestEndsAtOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CreateStorePromoRuleEcommerceRequestEndsAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestEndsAtZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CreateStorePromoRuleEcommerceRequestEndsAtOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
