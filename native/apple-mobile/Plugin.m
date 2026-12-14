#import "SurfaceApplePlugin.h"

SURFACE_APPLE_PLUGIN(force_update, ^(NSString *op, NSDictionary *args, SurfaceCompletion done) {
    NSBundle *bundle = NSBundle.mainBundle;
    if ([op isEqualToString:@"check"]) {
        NSInteger build = [[bundle objectForInfoDictionaryKey:@"CFBundleVersion"] integerValue];
        NSNumber *minimum = args[@"minimum"];
        if (build < 1 || ![minimum isKindOfClass:NSNumber.class] || minimum.integerValue < 1) {
            done(nil, @"Expected positive integer build numbers"); return;
        }
        done(@{@"installed":@(build), @"minimum":minimum, @"required":@(build < minimum.integerValue)}, nil);
        return;
    }
    if (![op isEqualToString:@"openStore"]) { done(nil, @"Unknown update operation"); return; }
    NSString *store = [bundle objectForInfoDictionaryKey:@"SurfaceAppStoreID"];
    if (![store isKindOfClass:NSString.class] || !store.length ||
        [store rangeOfCharacterFromSet:NSCharacterSet.decimalDigitCharacterSet.invertedSet].location != NSNotFound) {
        done(nil, @"Configure SurfaceAppStoreID with the numeric App Store ID"); return;
    }
    NSURL *url = [NSURL URLWithString:[@"https://apps.apple.com/app/id" stringByAppendingString:store]];
    [UIApplication.sharedApplication openURL:url options:@{} completionHandler:^(BOOL ok) { done(@(ok), nil); }];
})
