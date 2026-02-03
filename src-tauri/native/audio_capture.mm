#import <Foundation/Foundation.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <AVFoundation/AVFoundation.h>
#include "audio_capture.h"
#include <thread>
#include <string>

static std::string last_error;

// オーディオキャプチャクラス
API_AVAILABLE(macos(12.3))
@interface AudioCapture : NSObject <SCStreamDelegate, SCStreamOutput>
@property (nonatomic, strong) SCStream *stream;
@property (nonatomic, assign) AudioDataCallback callback;
@property (nonatomic, assign) void *userData;
@property (nonatomic, strong) dispatch_queue_t outputQueue;
@end

@implementation AudioCapture

- (instancetype)initWithCallback:(AudioDataCallback)callback userData:(void *)userData {
    self = [super init];
    if (self) {
        self.callback = callback;
        self.userData = userData;
        self.outputQueue = dispatch_queue_create("com.voice-recorder.audio-output", DISPATCH_QUEUE_SERIAL);
    }
    return self;
}

- (BOOL)start API_AVAILABLE(macos(12.3)) {
    @try {
        // 利用可能なコンテンツを取得
        __block BOOL success = NO;
        __block NSError *error = nil;

        dispatch_semaphore_t semaphore = dispatch_semaphore_create(0);

        [SCShareableContent getShareableContentWithCompletionHandler:^(SCShareableContent *content, NSError *err) {
            if (err) {
                error = err;
                dispatch_semaphore_signal(semaphore);
                return;
            }

            // ディスプレイを取得（システムオーディオをキャプチャするため）
            SCDisplay *display = content.displays.firstObject;
            if (!display) {
                error = [NSError errorWithDomain:@"AudioCapture" code:-1 userInfo:@{NSLocalizedDescriptionKey: @"No display found"}];
                dispatch_semaphore_signal(semaphore);
                return;
            }

            // コンテンツフィルターを作成（ディスプレイ全体）
            SCContentFilter *filter = [[SCContentFilter alloc] initWithDisplay:display excludingWindows:@[]];

            // ストリーム設定を作成
            SCStreamConfiguration *config = [[SCStreamConfiguration alloc] init];

            // オーディオのみをキャプチャ
            if (@available(macOS 13.0, *)) {
                config.capturesAudio = YES;
            }
            // sampleRateを削除してデフォルト（システム設定）を使用
            // これにより、Musicアプリの44.1kHzがそのまま録音される
            // config.sampleRate = 48000;
            // channelCountは削除（macOS 13.0以降でのみ有効なため、デフォルトを使用）

            // 画面キャプチャは最小限に設定
            config.width = 10;
            config.height = 10;
            config.minimumFrameInterval = CMTimeMake(1, 1);  // 1 FPS
            config.queueDepth = 5;  // バッファを増やして安定性向上（2→5）

            // ストリームを作成
            self.stream = [[SCStream alloc] initWithFilter:filter configuration:config delegate:self];

            // オーディオ出力を追加
            NSError *addOutputError = nil;
            BOOL added = NO;
            if (@available(macOS 13.0, *)) {
                added = [self.stream addStreamOutput:self type:SCStreamOutputTypeAudio sampleHandlerQueue:self.outputQueue error:&addOutputError];
            }

            if (!added || addOutputError) {
                error = addOutputError;
                dispatch_semaphore_signal(semaphore);
                return;
            }

            // ストリームを開始
            [self.stream startCaptureWithCompletionHandler:^(NSError *startError) {
                if (startError) {
                    error = startError;
                } else {
                    success = YES;
                }
                dispatch_semaphore_signal(semaphore);
            }];
        }];

        // 完了を待つ（最大10秒）
        dispatch_time_t timeout = dispatch_time(DISPATCH_TIME_NOW, 10 * NSEC_PER_SEC);
        if (dispatch_semaphore_wait(semaphore, timeout) != 0) {
            last_error = "Timeout waiting for capture to start";
            return NO;
        }

        if (error) {
            last_error = std::string([error.localizedDescription UTF8String]);
            return NO;
        }

        return success;
    }
    @catch (NSException *exception) {
        last_error = std::string([[exception reason] UTF8String]);
        return NO;
    }
}

- (void)stop API_AVAILABLE(macos(12.3)) {
    if (self.stream) {
        [self.stream stopCaptureWithCompletionHandler:^(NSError *error) {
            if (error) {
                NSLog(@"Error stopping capture: %@", error);
            }
        }];
        self.stream = nil;
    }
}

// SCStreamOutputプロトコルの実装
- (void)stream:(SCStream *)stream didOutputSampleBuffer:(CMSampleBufferRef)sampleBuffer ofType:(SCStreamOutputType)type API_AVAILABLE(macos(12.3)) {
    if (@available(macOS 13.0, *)) {
        if (type == SCStreamOutputTypeAudio && self.callback) {
        // オーディオフォーマットを取得
        CMFormatDescriptionRef formatDesc = CMSampleBufferGetFormatDescription(sampleBuffer);
        const AudioStreamBasicDescription *asbd = CMAudioFormatDescriptionGetStreamBasicDescription(formatDesc);

        if (!asbd) {
            return;
        }

        // フレーム数を取得
        CMItemCount numFrames = CMSampleBufferGetNumSamples(sampleBuffer);
        uint32_t channelCount = asbd->mChannelsPerFrame;
        uint32_t sampleRate = (uint32_t)asbd->mSampleRate;

        // デバッグログ（初回のみ）
        static bool logged = false;
        if (!logged) {
            NSLog(@"[AudioCapture] Format: sampleRate=%f, channels=%d, bytesPerFrame=%d, bitsPerChannel=%d, formatFlags=0x%x",
                  asbd->mSampleRate, asbd->mChannelsPerFrame, asbd->mBytesPerFrame, asbd->mBitsPerChannel, asbd->mFormatFlags);
            NSLog(@"[AudioCapture] Interleaved: %s", (asbd->mFormatFlags & kAudioFormatFlagIsNonInterleaved) ? "NO (Planar)" : "YES");
            logged = true;
        }

        // フォーマットフラグからインターリーブ/プレーナーを判定
        BOOL isInterleaved = !(asbd->mFormatFlags & kAudioFormatFlagIsNonInterleaved);

        if (!logged) {
            NSLog(@"[AudioCapture] isInterleaved = %s", isInterleaved ? "YES" : "NO");
        }

        if (isInterleaved) {
            // インターリーブ形式: CMBlockBufferから直接取得
            CMBlockBufferRef blockBuffer = CMSampleBufferGetDataBuffer(sampleBuffer);
            if (!blockBuffer) {
                NSLog(@"[AudioCapture] No block buffer");
                return;
            }

            size_t length = 0;
            char *dataPointer = NULL;
            OSStatus status = CMBlockBufferGetDataPointer(blockBuffer, 0, NULL, &length, &dataPointer);

            if (status != noErr || !dataPointer) {
                NSLog(@"[AudioCapture] Failed to get data pointer: %d", (int)status);
                return;
            }

            const float *samples = (const float *)dataPointer;
            uint32_t totalSampleCount = (uint32_t)(numFrames * channelCount);

            if (!logged) {
                NSLog(@"[AudioCapture] Interleaved format: numFrames=%lld, totalSampleCount=%u, dataSize=%zu",
                      (long long)numFrames, totalSampleCount, length);
                NSLog(@"[AudioCapture] First 4 samples: [%.6f, %.6f, %.6f, %.6f]",
                      samples[0], samples[1], samples[2], samples[3]);
            }

            self.callback(samples, totalSampleCount, channelCount, sampleRate, self.userData);
        } else {
            // プレーナー形式: AudioBufferListを使用
            if (!logged) {
                NSLog(@"[AudioCapture] Entering planar format processing");
            }

            size_t bufferListSizeOut = 0;
            OSStatus status = CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
                sampleBuffer,
                &bufferListSizeOut,
                NULL,
                0,
                NULL,
                NULL,
                0,
                NULL
            );

            if (status != noErr) {
                NSLog(@"[AudioCapture] Failed to get AudioBufferList size: %d", (int)status);
                return;
            }

            if (!logged) {
                NSLog(@"[AudioCapture] AudioBufferList size: %zu", bufferListSizeOut);
            }

            AudioBufferList *audioBufferList = (AudioBufferList *)malloc(bufferListSizeOut);
            CMBlockBufferRef blockBuffer = NULL;

            status = CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
                sampleBuffer,
                NULL,
                audioBufferList,
                bufferListSizeOut,
                NULL,
                NULL,
                kCMSampleBufferFlag_AudioBufferList_Assure16ByteAlignment,
                &blockBuffer
            );

            if (status != noErr || !blockBuffer) {
                NSLog(@"[AudioCapture] Failed to get AudioBufferList: %d", (int)status);
                free(audioBufferList);
                return;
            }

            if (!logged) {
                NSLog(@"[AudioCapture] AudioBufferList retrieved successfully, mNumberBuffers=%u",
                      audioBufferList->mNumberBuffers);
                for (uint32_t i = 0; i < audioBufferList->mNumberBuffers; i++) {
                    NSLog(@"[AudioCapture] Buffer[%u]: channels=%u, dataByteSize=%u",
                          i, audioBufferList->mBuffers[i].mNumberChannels, audioBufferList->mBuffers[i].mDataByteSize);
                }
            }

            // インターリーブバッファを作成
            uint32_t totalSampleCount = (uint32_t)(numFrames * channelCount);
            float *interleavedBuffer = (float *)malloc(totalSampleCount * sizeof(float));

            // 各チャンネルのデータをインターリーブ
            for (uint32_t frame = 0; frame < numFrames; frame++) {
                for (uint32_t ch = 0; ch < channelCount; ch++) {
                    const float *channelData = (const float *)audioBufferList->mBuffers[ch].mData;
                    interleavedBuffer[frame * channelCount + ch] = channelData[frame];
                }
            }

            if (!logged) {
                NSLog(@"[AudioCapture] Planar format converted to interleaved: numFrames=%lld, totalSampleCount=%u",
                      (long long)numFrames, totalSampleCount);
                NSLog(@"[AudioCapture] First 4 samples: [%.6f, %.6f, %.6f, %.6f]",
                      interleavedBuffer[0], interleavedBuffer[1], interleavedBuffer[2], interleavedBuffer[3]);
                logged = true;
            }

            self.callback(interleavedBuffer, totalSampleCount, channelCount, sampleRate, self.userData);

            // メモリ解放
            free(interleavedBuffer);
            free(audioBufferList);
            CFRelease(blockBuffer);
        }
        }
    }
}

// SCStreamDelegateプロトコルの実装
- (void)stream:(SCStream *)stream didStopWithError:(NSError *)error API_AVAILABLE(macos(12.3)) {
    if (error) {
        NSLog(@"Stream stopped with error: %@", error);
        last_error = std::string([error.localizedDescription UTF8String]);
    }
}

@end

// C APIの実装
AudioCaptureHandle audio_capture_start(AudioDataCallback callback, void *user_data) {
    @autoreleasepool {
        if (@available(macOS 12.3, *)) {
            AudioCapture *capture = [[AudioCapture alloc] initWithCallback:callback userData:user_data];

            if ([capture start]) {
                [capture retain];
                return (__bridge void *)capture;
            }

            [capture release];
            return NULL;
        } else {
            last_error = "macOS 12.3 or later is required";
            return NULL;
        }
    }
}

void audio_capture_stop(AudioCaptureHandle handle) {
    if (!handle) return;

    @autoreleasepool {
        if (@available(macOS 12.3, *)) {
            AudioCapture *capture = (__bridge AudioCapture *)handle;
            [capture stop];
            [capture release];
        }
    }
}

const char* audio_capture_get_error(void) {
    return last_error.c_str();
}
