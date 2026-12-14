#import "SurfaceApplePlugin.h"
#import <AVFoundation/AVFoundation.h>

SURFACE_APPLE_PLUGIN(text_to_speech, ^(NSString *op, NSDictionary *args, SurfaceCompletion done) {
    static AVSpeechSynthesizer *speaker;
    if (!speaker) speaker = [AVSpeechSynthesizer new];
    if ([op isEqualToString:@"isSpeaking"]) { done(@(speaker.speaking), nil); return; }
    if ([op isEqualToString:@"stop"]) {
        [speaker stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];
        done(@YES, nil); return;
    }
    NSString *text = args[@"text"], *language = args[@"language"];
    if (![op isEqualToString:@"speak"] || ![text isKindOfClass:NSString.class] || !text.length ||
        ![language isKindOfClass:NSString.class] || ![args[@"rate"] isKindOfClass:NSNumber.class] ||
        [args[@"rate"] doubleValue] <= 0) { done(nil, @"Invalid speech request"); return; }
    AVSpeechUtterance *phrase = [AVSpeechUtterance speechUtteranceWithString:text];
    if (language.length) {
        phrase.voice = [AVSpeechSynthesisVoice voiceWithLanguage:language];
        if (!phrase.voice) { done(nil, @"Voice unavailable"); return; }
    }
    phrase.rate = MIN(AVSpeechUtteranceMaximumSpeechRate, MAX(AVSpeechUtteranceMinimumSpeechRate,
        AVSpeechUtteranceDefaultSpeechRate * [args[@"rate"] floatValue]));
    [speaker stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];
    [speaker speakUtterance:phrase];
    done(@YES, nil);
})
