pub mod download;
pub mod error;
pub mod registry;
pub mod sherpa_diarize;
pub mod sherpa_embed;
pub mod sherpa_stream;
pub mod sherpa_stt;
pub mod sherpa_tts;
pub mod storage;
pub mod types;
pub mod whisper;

pub use download::{
    temp_file_for, DownloadProgress, DownloadTransport, ModelDownloader, StreamedFile,
};
pub use error::InferError;
pub use registry::{
    ModelEntry, ModelKind, ModelRegistry, OnnxBundleShape, OnnxModelEntry, OnnxModelKind,
    OnnxVoice, WhisperModelEntry, DIARIZATION_EMBEDDING_ID, DIARIZATION_SEGMENTATION_ID,
    MATCHA_VOCODER_FILE, MATCHA_VOCODER_ID,
};
pub use sherpa_diarize::{DiarizationModels, DiarizationOpts, SpeakerDiarization, SpeakerSpan};
pub use sherpa_embed::{locate_embedding_model, SpeakerEmbedder, SPEAKER_EMBEDDING_SAMPLE_RATE_HZ};
pub use sherpa_stream::{
    find_streaming_model_files, SherpaStreamSession, SherpaStreamingInference, StreamingModelFiles,
};
pub use sherpa_stt::{plan_hotwords, HotwordPlan, SherpaSttInference, SttHotwords};

#[cfg(feature = "sherpa")]
pub use sherpa_stt::{find_stt_model_files, SttModelFiles};
pub use sherpa_tts::{find_tts_bundle, PcmChunkSink, SherpaTtsInference, TtsBundle, TtsModelPaths};
pub use storage::ModelStorage;
pub use types::{
    clamp_tts_speed, group_tokens_into_segments, join_segment_text, AudioPcm, StreamingCfg,
    SttResult, TimedSegment, TtsSynthOpts, WhisperOpts, MAX_TTS_SPEED, MIN_TTS_SPEED,
    STREAMING_SAMPLE_RATE_HZ, TOKEN_GROUP_GAP_MS, TOKEN_GROUP_MAX_CUE_MS,
};
pub use whisper::{centiseconds_to_ms, WhisperInference};

#[cfg(feature = "whisper")]
pub use whisper::WhisperRsInference;

#[cfg(feature = "sherpa")]
pub use sherpa_stream::SherpaOnnxStreamingInference;

#[cfg(feature = "sherpa")]
pub use sherpa_diarize::SherpaOnnxDiarization;

#[cfg(feature = "sherpa")]
pub use sherpa_embed::SherpaOnnxSpeakerEmbedder;

#[cfg(any(test, feature = "test-util"))]
pub use sherpa_embed::ScriptedEmbedder;

#[cfg(feature = "sherpa")]
pub use sherpa_stt::SherpaOnnxSttInference;

#[cfg(feature = "sherpa")]
pub use sherpa_tts::SherpaOnnxTtsInference;
