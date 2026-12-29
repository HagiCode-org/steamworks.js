use napi_derive::napi;

#[napi]
pub mod workshop {
    use napi::bindgen_prelude::{BigInt, Error};
    use steamworks::{AccountId, PublishedFileId};
    use tokio::sync::oneshot;

    use crate::api::localplayer::PlayerSteamId;
    use crate::api::workshop::workshop::UgcItemVisibility;

    #[napi]
    pub enum UGCQueryType {
        RankedByVote,
        RankedByPublicationDate,
        AcceptedForGameRankedByAcceptanceDate,
        RankedByTrend,
        FavoritedByFriendsRankedByPublicationDate,
        CreatedByFriendsRankedByPublicationDate,
        RankedByNumTimesReported,
        CreatedByFollowedUsersRankedByPublicationDate,
        NotYetRated,
        RankedByTotalVotesAsc,
        RankedByVotesUp,
        RankedByTextSearch,
        RankedByTotalUniqueSubscriptions,
        RankedByPlaytimeTrend,
        RankedByTotalPlaytime,
        RankedByAveragePlaytimeTrend,
        RankedByLifetimeAveragePlaytime,
        RankedByPlaytimeSessionsTrend,
        RankedByLifetimePlaytimeSessions,
        RankedByLastUpdatedDate,
    }

    impl From<UGCQueryType> for steamworks::UGCQueryType {
        fn from(val: UGCQueryType) -> Self {
            match val {
                UGCQueryType::RankedByVote => steamworks::UGCQueryType::RankedByVote,
                UGCQueryType::RankedByPublicationDate => {
                    steamworks::UGCQueryType::RankedByPublicationDate
                }
                UGCQueryType::AcceptedForGameRankedByAcceptanceDate => {
                    steamworks::UGCQueryType::AcceptedForGameRankedByAcceptanceDate
                }
                UGCQueryType::RankedByTrend => steamworks::UGCQueryType::RankedByTrend,
                UGCQueryType::FavoritedByFriendsRankedByPublicationDate => {
                    steamworks::UGCQueryType::FavoritedByFriendsRankedByPublicationDate
                }
                UGCQueryType::CreatedByFriendsRankedByPublicationDate => {
                    steamworks::UGCQueryType::CreatedByFriendsRankedByPublicationDate
                }
                UGCQueryType::RankedByNumTimesReported => {
                    steamworks::UGCQueryType::RankedByNumTimesReported
                }
                UGCQueryType::CreatedByFollowedUsersRankedByPublicationDate => {
                    steamworks::UGCQueryType::CreatedByFollowedUsersRankedByPublicationDate
                }
                UGCQueryType::NotYetRated => steamworks::UGCQueryType::NotYetRated,
                UGCQueryType::RankedByTotalVotesAsc => {
                    steamworks::UGCQueryType::RankedByTotalVotesAsc
                }
                UGCQueryType::RankedByVotesUp => steamworks::UGCQueryType::RankedByVotesUp,
                UGCQueryType::RankedByTextSearch => steamworks::UGCQueryType::RankedByTextSearch,
                UGCQueryType::RankedByTotalUniqueSubscriptions => {
                    steamworks::UGCQueryType::RankedByTotalUniqueSubscriptions
                }
                UGCQueryType::RankedByPlaytimeTrend => {
                    steamworks::UGCQueryType::RankedByPlaytimeTrend
                }
                UGCQueryType::RankedByTotalPlaytime => {
                    steamworks::UGCQueryType::RankedByTotalPlaytime
                }
                UGCQueryType::RankedByAveragePlaytimeTrend => {
                    steamworks::UGCQueryType::RankedByAveragePlaytimeTrend
                }
                UGCQueryType::RankedByLifetimeAveragePlaytime => {
                    steamworks::UGCQueryType::RankedByLifetimeAveragePlaytime
                }
                UGCQueryType::RankedByPlaytimeSessionsTrend => {
                    steamworks::UGCQueryType::RankedByPlaytimeSessionsTrend
                }
                UGCQueryType::RankedByLifetimePlaytimeSessions => {
                    steamworks::UGCQueryType::RankedByLifetimePlaytimeSessions
                }
                UGCQueryType::RankedByLastUpdatedDate => {
                    steamworks::UGCQueryType::RankedByLastUpdatedDate
                }
            }
        }
    }

    #[napi]
    pub enum UGCType {
        Items,
        ItemsMtx,
        ItemsReadyToUse,
        Collections,
        Artwork,
        Videos,
        Screenshots,
        AllGuides,
        WebGuides,
        IntegratedGuides,
        UsableInGame,
        ControllerBindings,
        GameManagedItems,
        All,
    }

    impl From<UGCType> for steamworks::UGCType {
        fn from(val: UGCType) -> Self {
            match val {
                UGCType::Items => steamworks::UGCType::Items,
                UGCType::ItemsMtx => steamworks::UGCType::ItemsMtx,
                UGCType::ItemsReadyToUse => steamworks::UGCType::ItemsReadyToUse,
                UGCType::Collections => steamworks::UGCType::Collections,
                UGCType::Artwork => steamworks::UGCType::Artwork,
                UGCType::Videos => steamworks::UGCType::Videos,
                UGCType::Screenshots => steamworks::UGCType::Screenshots,
                UGCType::AllGuides => steamworks::UGCType::AllGuides,
                UGCType::WebGuides => steamworks::UGCType::WebGuides,
                UGCType::IntegratedGuides => steamworks::UGCType::IntegratedGuides,
                UGCType::UsableInGame => steamworks::UGCType::UsableInGame,
                UGCType::ControllerBindings => steamworks::UGCType::ControllerBindings,
                UGCType::GameManagedItems => steamworks::UGCType::GameManagedItems,
                UGCType::All => steamworks::UGCType::All,
            }
        }
    }

    #[napi]
    pub enum UserListType {
        Published,
        VotedOn,
        VotedUp,
        VotedDown,
        // Deprecated: WillVoteLater,
        Favorited,
        Subscribed,
        UsedOrPlayed,
        Followed,
    }

    impl From<UserListType> for steamworks::UserList {
        fn from(val: UserListType) -> Self {
            match val {
                UserListType::Published => steamworks::UserList::Published,
                UserListType::VotedOn => steamworks::UserList::VotedOn,
                UserListType::VotedUp => steamworks::UserList::VotedUp,
                UserListType::VotedDown => steamworks::UserList::VotedDown,
                // UserListType::WillVoteLater => steamworks::UserList::WillVoteLater, // Deprecated
                UserListType::Favorited => steamworks::UserList::Favorited,
                UserListType::Subscribed => steamworks::UserList::Subscribed,
                UserListType::UsedOrPlayed => steamworks::UserList::UsedOrPlayed,
                UserListType::Followed => steamworks::UserList::Followed,
            }
        }
    }

    #[napi]
    pub enum UserListOrder {
        CreationOrderAsc,
        CreationOrderDesc,
        TitleAsc,
        LastUpdatedDesc,
        SubscriptionDateDesc,
        VoteScoreDesc,
        ForModeration,
    }

    impl From<UserListOrder> for steamworks::UserListOrder {
        fn from(val: UserListOrder) -> Self {
            match val {
                UserListOrder::CreationOrderAsc => steamworks::UserListOrder::CreationOrderAsc,
                UserListOrder::CreationOrderDesc => steamworks::UserListOrder::CreationOrderDesc,
                UserListOrder::TitleAsc => steamworks::UserListOrder::TitleAsc,
                UserListOrder::LastUpdatedDesc => steamworks::UserListOrder::LastUpdatedDesc,
                UserListOrder::SubscriptionDateDesc => {
                    steamworks::UserListOrder::SubscriptionDateDesc
                }
                UserListOrder::VoteScoreDesc => steamworks::UserListOrder::VoteScoreDesc,
                UserListOrder::ForModeration => steamworks::UserListOrder::ForModeration,
            }
        }
    }

    #[derive(Debug)]
    #[napi(object)]
    pub struct WorkshopItemStatistic {
        pub num_subscriptions: Option<BigInt>, //   0	gets the number of subscriptions.
        pub num_favorites: Option<BigInt>,     //   1	gets the number of favorites.
        pub num_followers: Option<BigInt>,     //   2	gets the number of followers.
        pub num_unique_subscriptions: Option<BigInt>, // 3	gets the number of unique subscriptions.
        pub num_unique_favorites: Option<BigInt>, // 4	gets the number of unique favorites.
        pub num_unique_followers: Option<BigInt>, // 5	gets the number of unique followers.
        pub num_unique_website_views: Option<BigInt>, //  6	gets the number of unique views the item has on its steam workshop page.
        pub report_score: Option<BigInt>, //    7	gets the number of times the item has been reported.
        pub num_seconds_played: Option<BigInt>, //   8	gets the total number of seconds this item has been used across all players.
        pub num_playtime_sessions: Option<BigInt>, //    9	gets the total number of play sessions this item has been used in.
        pub num_comments: Option<BigInt>, //    10	gets the number of comments on the items that steam has on its steam workshop page.
        pub num_seconds_played_during_time_period: Option<BigInt>, //   11	gets the number of seconds this item has been used over the given time period.
        pub num_playtime_sessions_during_time_period: Option<BigInt>, //    12	Gets the number of sessions this item has been used in over the given time period.
    }

    impl WorkshopItemStatistic {
        fn from_query_results(results: &steamworks::QueryResults, index: u32) -> Self {
            Self {
                num_subscriptions: results
                    .statistic(index, steamworks::UGCStatisticType::Subscriptions)
                    .map(BigInt::from),
                num_favorites: results
                    .statistic(index, steamworks::UGCStatisticType::Favorites)
                    .map(BigInt::from),
                num_followers: results
                    .statistic(index, steamworks::UGCStatisticType::Followers)
                    .map(BigInt::from),
                num_unique_subscriptions: results
                    .statistic(index, steamworks::UGCStatisticType::UniqueSubscriptions)
                    .map(BigInt::from),
                num_unique_favorites: results
                    .statistic(index, steamworks::UGCStatisticType::UniqueFavorites)
                    .map(BigInt::from),
                num_unique_followers: results
                    .statistic(index, steamworks::UGCStatisticType::UniqueFollowers)
                    .map(BigInt::from),
                num_unique_website_views: results
                    .statistic(index, steamworks::UGCStatisticType::UniqueWebsiteViews)
                    .map(BigInt::from),
                report_score: results
                    .statistic(index, steamworks::UGCStatisticType::Reports)
                    .map(BigInt::from),
                num_seconds_played: results
                    .statistic(index, steamworks::UGCStatisticType::SecondsPlayed)
                    .map(BigInt::from),
                num_playtime_sessions: results
                    .statistic(index, steamworks::UGCStatisticType::PlaytimeSessions)
                    .map(BigInt::from),
                num_comments: results
                    .statistic(index, steamworks::UGCStatisticType::Comments)
                    .map(BigInt::from),
                num_seconds_played_during_time_period: results
                    .statistic(
                        index,
                        steamworks::UGCStatisticType::SecondsPlayedDuringTimePeriod,
                    )
                    .map(BigInt::from),
                num_playtime_sessions_during_time_period: results
                    .statistic(
                        index,
                        steamworks::UGCStatisticType::PlaytimeSessionsDuringTimePeriod,
                    )
                    .map(BigInt::from),
            }
        }
    }

    /// Preview types for workshop item additional previews.
    /// See: https://partner.steamgames.com/doc/api/ISteamUGC#EItemPreviewType
    #[derive(Debug)]
    #[napi]
    pub enum ItemPreviewType {
        /// Standard image file (e.g., jpg, png, gif, etc.)
        Image = 0,
        /// YouTube video ID is stored
        YouTubeVideo = 1,
        /// Sketchfab model ID is stored
        Sketchfab = 2,
        /// Cube map in horizontal cross layout
        EnvironmentMapHorizontalCross = 3,
        /// Environment map in latitude/longitude format
        EnvironmentMapLatLong = 4,
        /// Clip ID is stored
        Clip = 5,
        /// Reserved max value for custom types
        ReservedMax = 255,
    }

    impl From<steamworks::sys::EItemPreviewType> for ItemPreviewType {
        fn from(preview_type: steamworks::sys::EItemPreviewType) -> Self {
            match preview_type {
                steamworks::sys::EItemPreviewType::k_EItemPreviewType_Image => ItemPreviewType::Image,
                steamworks::sys::EItemPreviewType::k_EItemPreviewType_YouTubeVideo => {
                    ItemPreviewType::YouTubeVideo
                }
                steamworks::sys::EItemPreviewType::k_EItemPreviewType_Sketchfab => ItemPreviewType::Sketchfab,
                steamworks::sys::EItemPreviewType::k_EItemPreviewType_EnvironmentMap_HorizontalCross => {
                    ItemPreviewType::EnvironmentMapHorizontalCross
                }
                steamworks::sys::EItemPreviewType::k_EItemPreviewType_EnvironmentMap_LatLong => {
                    ItemPreviewType::EnvironmentMapLatLong
                }
                steamworks::sys::EItemPreviewType::k_EItemPreviewType_Clip => ItemPreviewType::Clip,
                _ => ItemPreviewType::ReservedMax,
            }
        }
    }

    /// Additional preview media for a workshop item.
    #[derive(Debug)]
    #[napi(object)]
    pub struct AdditionalPreview {
        /// URL or video ID for the preview (e.g., YouTube video ID, Sketchfab model ID, or image URL)
        pub url_or_video_id: String,
        /// Original filename of the preview
        pub original_filename: String,
        /// Type of preview (image, video, sketchfab model, etc.)
        pub preview_type: ItemPreviewType,
    }

    /// A game version (Steam branch) range a Workshop item is valid for.
    /// `minBranch` / `maxBranch` are branch names such as `open_beta`. An open end is left out
    /// (`undefined`): no `minBranch` starts at the earliest branch, no `maxBranch` runs through the newest.
    #[derive(Debug)]
    #[napi(object)]
    pub struct SupportedGameVersion {
        pub min_branch: Option<String>,
        pub max_branch: Option<String>,
    }

    /// Helper function to extract additional previews from Steam API query results.
    fn get_additional_previews(
        results: &steamworks::QueryResults,
        index: u32,
    ) -> Option<Vec<AdditionalPreview>> {
        let num_previews = results.num_additional_previews(index);

        if num_previews == 0 {
            return None;
        }

        let mut previews = Vec::with_capacity(num_previews as usize);

        for preview_index in 0..num_previews {
            if let Some((url_or_video_id, original_filename, preview_type)) =
                results.get_additional_preview(index, preview_index)
            {
                previews.push(AdditionalPreview {
                    url_or_video_id,
                    original_filename,
                    preview_type: ItemPreviewType::from(preview_type),
                });
            }
        }

        if previews.is_empty() {
            None
        } else {
            Some(previews)
        }
    }

    #[derive(Debug)]
    #[napi(object)]
    pub struct WorkshopItem {
        /// The Workshop item's published file id.
        pub published_file_id: BigInt,
        /// The app id that created the item.
        pub creator_app_id: Option<u32>,
        /// The app id that uses the item.
        pub consumer_app_id: Option<u32>,
        /// The item's title.
        pub title: String,
        /// The item's description.
        pub description: String,
        /// The Steam account that owns the item.
        pub owner: PlayerSteamId,
        /// Time created in unix epoch seconds format
        pub time_created: u32,
        /// Time updated in unix epoch seconds format
        pub time_updated: u32,
        /// Time when the user added the published item to their list (not always applicable), provided in Unix epoch format (time since Jan 1st, 1970).
        pub time_added_to_user_list: u32,
        /// Who can see the item: Public, FriendsOnly, Private or Unlisted.
        pub visibility: UgcItemVisibility,
        /// Whether Steam has banned the item.
        pub banned: bool,
        /// Whether Steam has accepted the item for use.
        pub accepted_for_use: bool,
        /// The item's tags.
        pub tags: Vec<String>,
        /// Whether Steam cut the tag list short.
        pub tags_truncated: bool,
        pub url: String,
        /// Number of upvotes the item has.
        pub num_upvotes: u32,
        /// Number of downvotes the item has.
        pub num_downvotes: u32,
        /// Number of required items the item has.
        pub num_children: u32,
        /// URL of the item's main preview image, when Steam returns one.
        pub preview_url: Option<String>,
        /// Counts for the item, such as subscriptions and favorites.
        pub statistics: WorkshopItemStatistic, // Is it necessary to design this as optional?
        /// Ids of the item's required items. Present only with `returnChildren`.
        pub children: Option<Vec<BigInt>>,
        /// Additional preview media (images, videos, etc.) for the workshop item
        pub additional_previews: Option<Vec<AdditionalPreview>>,
        /// The item's developer metadata. Present only with `includeMetadata`, when the item has any.
        pub metadata: Option<String>,
        /// The item's key-value tags. Present only with `returnKeyValueTags`.
        pub key_value_tags: Option<Vec<crate::api::workshop::workshop::KeyValueTag>>,
        /// Game versions (Steam branches) the item is valid for. Empty when Steam returns no range.
        pub supported_game_versions: Vec<SupportedGameVersion>,
    }

    impl WorkshopItem {
        fn from_query_results(
            results: &steamworks::QueryResults,
            index: u32,
            return_children: bool,
            return_key_value_tags: bool,
            return_additional_previews: bool,
        ) -> Option<Self> {
            results.get(index).map(|item| {
                let children = if return_children {
                    results
                        .get_children(index)
                        .map(|child_ids| child_ids.iter().map(|id| BigInt::from(id.0)).collect())
                } else {
                    None
                };

                let additional_previews = if return_additional_previews {
                    get_additional_previews(results, index)
                } else {
                    None
                };

                Self {
                    published_file_id: BigInt::from(item.published_file_id.0),
                    creator_app_id: item.creator_app_id.map(|id| id.0),
                    consumer_app_id: item.consumer_app_id.map(|id| id.0),
                    title: item.title,
                    description: item.description,
                    owner: PlayerSteamId::from_steamid(item.owner),
                    time_created: item.time_created,
                    time_updated: item.time_updated,
                    time_added_to_user_list: item.time_added_to_user_list,
                    visibility: item.visibility.into(),
                    banned: item.banned,
                    accepted_for_use: item.accepted_for_use,
                    tags: item.tags,
                    tags_truncated: item.tags_truncated,
                    url: item.url,
                    num_upvotes: item.num_upvotes,
                    num_downvotes: item.num_downvotes,
                    num_children: item.num_children,
                    preview_url: results.preview_url(index),
                    statistics: WorkshopItemStatistic::from_query_results(results, index),
                    children,
                    additional_previews,
                    metadata: results
                        .get_metadata(index)
                        .map(|bytes| {
                            String::from_utf8_lossy(&bytes)
                                .trim_end_matches('\0')
                                .to_string()
                        })
                        .filter(|text| !text.is_empty()),
                    key_value_tags: return_key_value_tags.then(|| {
                        (0..results.key_value_tags(index))
                            .filter_map(|i| results.get_key_value_tag(index, i))
                            .map(|(key, value)| crate::api::workshop::workshop::KeyValueTag {
                                key,
                                value,
                            })
                            .collect()
                    }),
                    supported_game_versions: results
                        .supported_game_versions(index)
                        .into_iter()
                        .map(|version| SupportedGameVersion {
                            min_branch: version.min,
                            max_branch: version.max,
                        })
                        .collect(),
                }
            })
        }
    }

    #[derive(Debug)]
    #[napi(object)]
    pub struct WorkshopPaginatedResult {
        /// The entries of this page; `null` where Steam returned no record.
        pub items: Vec<Option<WorkshopItem>>,
        /// The number of entries Steam returned on this page.
        pub returned_results: u32,
        /// The number of matches across all pages.
        pub total_results: u32,
        /// Whether the answer came from Steam's cache.
        pub was_cached: bool,
    }

    impl WorkshopPaginatedResult {
        fn from_query_results(
            query_results: steamworks::QueryResults,
            return_children: bool,
            return_key_value_tags: bool,
            return_additional_previews: bool,
        ) -> Self {
            Self {
                items: (0..query_results.returned_results())
                    .map(|i| {
                        WorkshopItem::from_query_results(
                            &query_results,
                            i,
                            return_children,
                            return_key_value_tags,
                            return_additional_previews,
                        )
                    })
                    .collect(),
                returned_results: query_results.returned_results(),
                total_results: query_results.total_results(),
                was_cached: query_results.was_cached(),
            }
        }
    }

    #[derive(Debug)]
    #[napi(object)]
    pub struct WorkshopItemsResult {
        /// One entry per record Steam returned; `null` where Steam returned no record.
        pub items: Vec<Option<WorkshopItem>>,
        /// Whether the answer came from Steam's cache.
        pub was_cached: bool,
    }

    impl WorkshopItemsResult {
        fn from_query_results(
            query_results: steamworks::QueryResults,
            return_children: bool,
            return_key_value_tags: bool,
            return_additional_previews: bool,
        ) -> Self {
            Self {
                items: (0..query_results.returned_results())
                    .map(|i| {
                        WorkshopItem::from_query_results(
                            &query_results,
                            i,
                            return_children,
                            return_key_value_tags,
                            return_additional_previews,
                        )
                    })
                    .collect(),
                was_cached: query_results.was_cached(),
            }
        }
    }

    #[derive(Debug)]
    #[napi(object)]
    pub struct WorkshopItemQueryConfig {
        /// Oldest cached answer Steam may return, in seconds.
        pub cached_response_max_age: Option<u32>,
        /// Return the item's developer metadata.
        pub include_metadata: Option<bool>,
        /// Return the long description of the item.
        pub include_long_description: Option<bool>,
        /// Fill `additionalPreviews` on each returned item.
        pub include_additional_previews: Option<bool>,
        /// Return only the item ids, not the item details.
        pub only_ids: Option<bool>,
        /// Return only the total number of matches.
        pub only_total: Option<bool>,
        /// Steam language code for the returned title and description, such as `schinese`.
        pub language: Option<String>,
        /// Match items that have any of the required tags, instead of all of them.
        pub match_any_tag: Option<bool>,
        /// Tags an item must have.
        pub required_tags: Option<Vec<String>>,
        /// Tags an item must not have.
        pub excluded_tags: Option<Vec<String>>,
        /// Full-text search string.
        pub search_text: Option<String>,
        /// Number of days considered when ranking items by trend.
        pub ranked_by_trend_days: Option<u32>,
        /// Fill `children` with the ids of each item's required items.
        pub return_children: Option<bool>,
        /// Fill `keyValueTags` with each item's key-value tags.
        pub return_key_value_tags: Option<bool>,
    }

    #[derive(Debug)]
    #[napi(object)]
    pub struct AppIDs {
        pub creator: Option<u32>,
        pub consumer: Option<u32>,
    }

    fn handle_query_config(
        mut query_handle: steamworks::QueryHandle,
        query_config: Option<WorkshopItemQueryConfig>,
    ) -> steamworks::QueryHandle {
        // Apply statistics query parameters if provided
        if let Some(query_config) = query_config {
            if let Some(cached_response_max_age) = query_config.cached_response_max_age {
                query_handle = query_handle.set_allow_cached_response(cached_response_max_age);
            }
            if let Some(include_metadata) = query_config.include_metadata {
                query_handle = query_handle.set_return_metadata(include_metadata);
            }
            if let Some(include_long_description) = query_config.include_long_description {
                query_handle = query_handle.set_return_long_description(include_long_description);
            }
            if let Some(include_additional_previews) = query_config.include_additional_previews {
                query_handle =
                    query_handle.set_return_additional_previews(include_additional_previews)
            }
            if let Some(only_ids) = query_config.only_ids {
                query_handle = query_handle.set_return_only_ids(only_ids)
            }
            if let Some(only_total) = query_config.only_total {
                query_handle = query_handle.set_return_total_only(only_total)
            }
            if let Some(language) = query_config.language {
                query_handle = query_handle.set_language(&language);
            }
            if let Some(match_any_tag) = query_config.match_any_tag {
                query_handle = query_handle.set_match_any_tag(match_any_tag);
            }
            if let Some(required_tags) = query_config.required_tags {
                for tag in required_tags {
                    query_handle = query_handle.add_required_tag(&tag);
                }
            }
            if let Some(excluded_tags) = query_config.excluded_tags {
                for tag in excluded_tags {
                    query_handle = query_handle.add_excluded_tag(&tag);
                }
            }
            if let Some(search_text) = query_config.search_text {
                query_handle = query_handle.set_search_text(&search_text);
            }
            if let Some(ranked_by_trend_days) = query_config.ranked_by_trend_days {
                query_handle = query_handle.set_ranked_by_trend_days(ranked_by_trend_days);
            }
            if let Some(return_kv) = query_config.return_key_value_tags {
                query_handle = query_handle.set_return_key_value_tags(return_kv);
            }
            if let Some(return_children) = query_config.return_children {
                query_handle = query_handle.set_return_children(return_children);
            }
        }
        query_handle
    }

    /// Gets one Workshop item by its published file id. The query runs through the Steam client, so a
    /// running Steam client is needed. Whether a logged-in account is also required is unverified
    /// against a live Steam client.
    ///
    /// Resolves with the item, or with `null` when the query returns no record for the id. The optional
    /// `children` field is filled only with `returnChildren`, and `additionalPreviews` only with
    /// `includeAdditionalPreviews`. Rejects when the query cannot be created or Steam returns an error.
    ///
    /// @param item - the Workshop item to read (its published file id)
    /// @param queryConfig - optional query options; see `WorkshopItemQueryConfig`. Omitted, no options are set.
    /// @returns the item, or `null` when the query returned no record for the id
    #[napi]
    pub async fn get_item(
        item: BigInt,
        query_config: Option<WorkshopItemQueryConfig>,
    ) -> Result<Option<WorkshopItem>, Error> {
        let client = crate::client::get_client();
        let (tx, rx) = oneshot::channel();

        let return_children = query_config
            .as_ref()
            .and_then(|c| c.return_children)
            .unwrap_or(false);
        let return_key_value_tags = query_config
            .as_ref()
            .and_then(|c| c.return_key_value_tags)
            .unwrap_or(false);

        let return_additional_previews = query_config
            .as_ref()
            .and_then(|c| c.include_additional_previews)
            .unwrap_or(false);

        {
            let mut query_handle = client
                .ugc()
                .query_item(PublishedFileId(item.get_u64().1))
                .map_err(|e| Error::from_reason(e.to_string()))?;

            query_handle = handle_query_config(query_handle, query_config);

            query_handle.fetch(move |fetch_result| {
                tx.send(fetch_result.map(|query_results| {
                    WorkshopItem::from_query_results(
                        &query_results,
                        0,
                        return_children,
                        return_key_value_tags,
                        return_additional_previews,
                    )
                }))
                .unwrap();
            });
        }

        rx.await
            .unwrap()
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Gets several Workshop items in one query. The query runs through the Steam client, so a running
    /// Steam client is needed. Whether a logged-in account is also required is unverified against a
    /// live Steam client.
    ///
    /// Resolves with `items` and `wasCached`. `items` has one entry per record Steam returned, and an
    /// entry is `null` where Steam returned no record. The entries are not matched back to the input
    /// ids, so use each item's `publishedFileId` to match them. Rejects when the query cannot be created
    /// or Steam returns an error.
    ///
    /// @param items - the published file ids to read
    /// @param queryConfig - optional query options; see `WorkshopItemQueryConfig`. Omitted, no options are set.
    /// @returns `items`, and `wasCached` for whether the answer came from Steam's cache
    #[napi]
    pub async fn get_items(
        items: Vec<BigInt>,
        query_config: Option<WorkshopItemQueryConfig>,
    ) -> Result<WorkshopItemsResult, Error> {
        let client = crate::client::get_client();
        let (tx, rx) = oneshot::channel();

        let return_children = query_config
            .as_ref()
            .and_then(|c| c.return_children)
            .unwrap_or(false);
        let return_key_value_tags = query_config
            .as_ref()
            .and_then(|c| c.return_key_value_tags)
            .unwrap_or(false);

        let return_additional_previews = query_config
            .as_ref()
            .and_then(|c| c.include_additional_previews)
            .unwrap_or(false);

        {
            let mut query_handle = client
                .ugc()
                .query_items(
                    items
                        .iter()
                        .map(|id| PublishedFileId(id.get_u64().1))
                        .collect(),
                )
                .map_err(|e| Error::from_reason(e.to_string()))?;

            query_handle = handle_query_config(query_handle, query_config);

            query_handle.fetch(move |fetch_result| {
                tx.send(fetch_result.map(|query_results| {
                    WorkshopItemsResult::from_query_results(
                        query_results,
                        return_children,
                        return_key_value_tags,
                        return_additional_previews,
                    )
                }))
                .unwrap();
            });
        }

        rx.await
            .unwrap()
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Queries one page of all Workshop items that match the given type, ranking and app ids. The query
    /// runs through the Steam client, so a running Steam client is needed. Whether a logged-in account
    /// is also required is unverified against a live Steam client.
    ///
    /// Resolves with `items` for this page, `returnedResults` (the number of entries on this page),
    /// `totalResults` (the matches across all pages) and `wasCached`. Entries are `null` where Steam
    /// returned no record. To read everything, keep requesting pages while the collected count is below
    /// `totalResults` and the last page returned items. The page size is set by Steam; the README and
    /// the skill give 50 per page, unverified against a live Steam client. Rejects when the query cannot
    /// be created or Steam returns an error.
    ///
    /// @param page - the page to read, passed to Steam as given; the first page index is unverified against a live Steam client
    /// @param queryType - the ranking and filter of the query, a `UGCQueryType` value such as `RankedByPublicationDate`
    /// @param itemType - the kind of item to list, a `UGCType` value such as `Items`
    /// @param creatorAppId - the app id that created the items
    /// @param consumerAppId - the app id that uses the items; Steam filters by both app ids
    /// @param queryConfig - optional query options; see `WorkshopItemQueryConfig`. Omitted, no options are set.
    /// @returns the page of items with `returnedResults`, `totalResults` and `wasCached`
    #[napi]
    pub async fn get_all_items(
        page: u32,
        query_type: UGCQueryType,
        item_type: UGCType,
        creator_app_id: u32,
        consumer_app_id: u32,
        query_config: Option<WorkshopItemQueryConfig>,
    ) -> Result<WorkshopPaginatedResult, Error> {
        let client = crate::client::get_client();
        let (tx, rx) = oneshot::channel();

        let return_children = query_config
            .as_ref()
            .and_then(|c| c.return_children)
            .unwrap_or(false);
        let return_key_value_tags = query_config
            .as_ref()
            .and_then(|c| c.return_key_value_tags)
            .unwrap_or(false);

        let return_additional_previews = query_config
            .as_ref()
            .and_then(|c| c.include_additional_previews)
            .unwrap_or(false);

        {
            // Start configuring the query for all items
            let mut query_handle = client
                .ugc()
                .query_all(
                    query_type.into(),
                    item_type.into(),
                    steamworks::AppIDs::Both {
                        creator: steamworks::AppId(creator_app_id),
                        consumer: steamworks::AppId(consumer_app_id),
                    },
                    page,
                )
                .map_err(|e| Error::from_reason(e.to_string()))?;

            query_handle = handle_query_config(query_handle, query_config);

            query_handle.fetch(move |fetch_result| {
                tx.send(fetch_result.map(|query_results| {
                    WorkshopPaginatedResult::from_query_results(
                        query_results,
                        return_children,
                        return_key_value_tags,
                        return_additional_previews,
                    )
                }))
                .unwrap();
            });
        }

        rx.await
            .unwrap()
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Queries one page of the Workshop items related to one user, such as their published, subscribed or
    /// favorited items. The query runs through the Steam client, so a running Steam client is needed.
    /// Whether a logged-in account is also required is unverified against a live Steam client.
    ///
    /// Resolves with the same fields as `getAllItems`: `items` for this page, `returnedResults`,
    /// `totalResults` and `wasCached`. Entries are `null` where Steam returned no record. Paging works as
    /// described for `getAllItems`. Rejects when the query cannot be created or Steam returns an error.
    ///
    /// @param page - the page to read, passed to Steam as given; the first page index is unverified against a live Steam client
    /// @param accountId - the 32-bit account id of the user (the lower 32 bits of their SteamID64)
    /// @param listType - which list to read, a `UserListType` value such as `Published` or `Subscribed`
    /// @param itemType - the kind of item to list, a `UGCType` value such as `Items`
    /// @param sortOrder - the order of the list, a `UserListOrder` value such as `LastUpdatedDesc`
    /// @param appIds - the `creator` and `consumer` app ids; a missing one is sent as `0`, and what Steam does with `0` is unverified
    /// @param queryConfig - optional query options; see `WorkshopItemQueryConfig`. Omitted, no options are set.
    /// @returns the page of items with `returnedResults`, `totalResults` and `wasCached`
    #[napi]
    pub async fn get_user_items(
        page: u32,
        account_id: u32,
        list_type: UserListType,
        item_type: UGCType,
        sort_order: UserListOrder,
        app_ids: AppIDs,
        query_config: Option<WorkshopItemQueryConfig>,
    ) -> Result<WorkshopPaginatedResult, Error> {
        let client = crate::client::get_client();
        let (tx, rx) = oneshot::channel();

        let return_children = query_config
            .as_ref()
            .and_then(|c| c.return_children)
            .unwrap_or(false);
        let return_key_value_tags = query_config
            .as_ref()
            .and_then(|c| c.return_key_value_tags)
            .unwrap_or(false);

        let return_additional_previews = query_config
            .as_ref()
            .and_then(|c| c.include_additional_previews)
            .unwrap_or(false);

        {
            // Start configuring the query for user items
            let mut query_handle = client
                .ugc()
                .query_user(
                    AccountId::from_raw(account_id),
                    list_type.into(),
                    item_type.into(),
                    sort_order.into(),
                    steamworks::AppIDs::Both {
                        creator: steamworks::AppId(app_ids.creator.unwrap_or(0)),
                        consumer: steamworks::AppId(app_ids.consumer.unwrap_or(0)),
                    },
                    page,
                )
                .map_err(|e| Error::from_reason(e.to_string()))?;

            query_handle = handle_query_config(query_handle, query_config);

            query_handle.fetch(move |fetch_result| {
                tx.send(fetch_result.map(|query_results| {
                    WorkshopPaginatedResult::from_query_results(
                        query_results,
                        return_children,
                        return_key_value_tags,
                        return_additional_previews,
                    )
                }))
                .unwrap();
            });
        }

        rx.await
            .unwrap()
            .map_err(|e| Error::from_reason(e.to_string()))
    }
}
