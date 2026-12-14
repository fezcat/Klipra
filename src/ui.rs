slint::slint! { #[edition = "1.19"]
import { ScrollView, Slider } from "std-widgets.slint";
global Typography {
    out property <float> scale: 0.9;
}
component Label inherits Text {
    color: #efeff1;
    vertical-alignment: center;
    overflow: elide;
    font-size: 14px * Typography.scale;
}
component Glyph inherits Rectangle {
    in property <string> name;
    in property <color> ink: #e8ebee;
    in property <length> side: 16px;
    if name == "add": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M4 10H16 M10 4V16";}
    if name == "play": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M5 3L16 10L5 17Z";}
    if name == "pause": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:2px;commands:"M6 4V16 M14 4V16";}
    if name == "stop": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M4 4H16V16H4Z";}
    if name == "prev": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M3 4V16 M16 4L7 10L16 16Z";}
    if name == "next": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M17 4V16 M4 4L13 10L4 16Z";}
    if name == "trash": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M3 5H17 M7 5V2H13V5 M5 5L6 17H14L15 5 M8 8V14 M12 8V14";}
    if name == "up": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M4 10L10 4L16 10 M10 4V17";}
    if name == "down": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M4 10L10 16L16 10 M10 16V3";}
    if name == "more": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M5 12L10 7L15 12";}
    if name == "less": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M5 8L10 13L15 8";}
    if name == "move": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M2 10H18 M6 6L2 10L6 14 M14 6L18 10L14 14";}
    if name == "grip": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M8 5V15 M12 5V15";}
    if name == "open": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M2 16V4H8L10 6H17V9 M2 16L5 9H18L15 16Z";}
    if name == "save": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M3 3H13L17 7V17H3Z M6 3V8H13V3 M6 17V12H14V17";}
    if name == "export": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M10 2V12 M5 8L10 13L15 8 M3 12V17H17V12";}
    if name == "muted": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.6px;commands:"M2 7H5L10 3V17L5 13H2Z M13 7L19 13 M13 13L19 7";}
    if name == "sound": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:1.5px;commands:"M2 8H5L10 4V16L5 12H2Z M13 7Q16 10 13 13 M15 4Q21 10 15 16";}
    if name == "tick": Path {width:root.side;height:root.side; x:(parent.width - self.width) / 2; y:(parent.height - self.height) / 2;viewbox-width:20;viewbox-height:20; stroke:root.ink; stroke-width:2px;commands:"M3 10L8 15L17 5";}
}
component Toggle inherits Rectangle {
    in property <string> label;
    in-out property <bool> checked;
    preferred-height:20px;
    accessible-role:checkbox;
    accessible-label:label;
    accessible-checked:checked;
    Rectangle {x:0px;width:15px;height:15px;y:(parent.height - self.height) / 2; border-radius:4px;
        border-width:1px;border-color:root.checked || touch.has-hover ? #60e7c4 : #82878c;
        background:root.checked ? #60e7c4 : #232628;
        if root.checked: Glyph {name:"tick";ink:#152e26;side:13px;}
    }
    Label {x:22px;width:parent.width - 22px;text:root.label;}
    touch:=TouchArea {mouse-cursor:pointer;clicked=>{root.checked=!root.checked;}}
}
component Btn inherits Rectangle {
    in property <string> label;
    in property <string> glyph;
    in property <bool> accent;
    in property <bool> enabled: true;
    in property <bool> flat;
    in property <length> fs: 14px * Typography.scale;
    in property <length> side: 16px;
    callback tap();
    accessible-role:button;
    accessible-label:root.label;
    accessible-enabled:root.enabled;
    accessible-action-default=>{if root.enabled {root.tap();}}
    min-width: 24px;
    preferred-height: 30px;
    background: area.pressed ? #455856 : area.has-hover ? (accent ? #82f0d7 : #33383a) : accent ? #60e7c4 : flat ? transparent : #292b2e;
    border-radius: 6px;
    border-width: flat || accent ? 0px : 1px;
    border-color: #3e4246;
    opacity: enabled ? 1 : 0.48;
    HorizontalLayout {alignment:center; spacing:5px;
        if root.glyph != "": Glyph {width:root.side;side:root.side;name:root.glyph;ink:root.accent ? #101718 : #eceff1;}
        if root.label != "": Label {text:root.label;font-size:root.fs;horizontal-alignment:center;color:root.accent ? #101718 : #f5f5f5;font-weight:600;}
    }
    area := TouchArea {enabled: root.enabled; mouse-cursor: pointer; clicked => {root.tap();} }
}
export struct Row { title:string, range:string, thumb:image, left:float, right:float }
export struct SavedRange { number:string, selected:string, saved:string }
component Choice inherits HorizontalLayout {
    in property <string> caption;
    in property <[string]> choices;
    in property <int> active;
    in property <bool> enabled:true;
    callback select(int);
    height:30px;spacing:5px;
    Label {text:root.caption;width:120px;color:#c5cbd0;}
    for label[i] in root.choices: Btn {
        label:label;accent:root.active == i;enabled:root.enabled;
        horizontal-stretch:1;tap=>{root.select(i);}
    }
}
export enum ExportPhase {closed, options, running, cancelling, success, failed}
export component App inherits Window {
    title: "Klipra";
    preferred-width: 1104px; preferred-height: 652px;
    min-width: 1040px; min-height: 650px;
    background: #101113;
    default-font-family: "Segoe UI";
    default-font-size: 12px * Typography.scale;
    icon: @image-url("k.png");
    in property <image> preview;
    in property <[image]> frames;
    in property <float> frame-ratio: 1.7778;
    in property <[Row]> rows;
    in property <[string]> sources;
    in property <int> current;
    in property <string> summary;
    in property <string> info;
    in property <string> status;
    in property <bool> playing;
    in property <bool> ready;
    in property <bool> draft;
    in property <bool> trimmed;
    in property <bool> direct;
    in property <ExportPhase> phase;
    out property <bool> export-open: root.phase != ExportPhase.closed;
    out property <bool> cancelling: root.phase == ExportPhase.cancelling;
    out property <bool> busy: root.phase == ExportPhase.running || root.cancelling;
    out property <bool> done: root.phase == ExportPhase.success;
    private property <bool> options: root.phase == ExportPhase.options;
    private property <bool> multiple: root.rows.length > 1;
    in property <int> progress;
    in property <int> container;
    in-out property <bool> high;
    in-out property <int> resolution;
    in property <string> export-scope;
    in property <[SavedRange]> saved-ranges;
    in property <string> export-note;
    in property <string> destination;
    in property <string> output-folder;
    in property <string> output-name;
    in property <float> pos;
    in property <string> clock;
    in-out property <float> lo:0;
    in-out property <float> hi:1;
    in property <string> start-time;
    in property <string> end-time;
    in-out property <bool> joined: true;
    in-out property <bool> exact: true;
    out property <bool> menu-open;
    out property <int> menu-index;
    out property <length> menu-offset;
    private property <length> item-height:32px;
    private property <int> visible-items:min(6,root.sources.length);
    function highlight(i:int) {
        root.menu-index=clamp(i,0,max(0,root.sources.length - 1));
        root.menu-offset=clamp(root.menu-offset,-root.menu-index * root.item-height,
            min(0px,(root.visible-items - root.menu-index - 1) * root.item-height));
    }
    function open-sources() {
        if root.sources.length > 0 {
            source-keys.focus();
            root.menu-offset=0px;
            root.highlight(root.current);
            root.menu-open=true;
        }
    }
    function choose-source(i:int) {
        root.menu-open=false;
        if i >= 0 && i < root.sources.length && i != root.current {root.action("source",i);}
    }
    changed sources=>{root.menu-open=false;}
    changed export-open=>{root.menu-open=false;}
    out property <float> rail-y:(rail.absolute-position.y + rail.height / 2) / 1px;
    out property <float> track-x:strip.absolute-position.x / 1px;
    out property <float> track-y:(strip.absolute-position.y + strip.height / 2) / 1px;
    out property <float> track-width:strip.width / 1px;
    out property <int> view-width: round(screen.width / 1px);
    out property <int> view-height: round(screen.height / 1px);
    callback action(string,int);
    callback seek(float);
    callback selection(float,float,int);
    callback scrubbing(bool);
    callback volume(int);
    out property <int> level: round(audio.value);
    out property <float> speaker-x: (speaker.absolute-position.x + speaker.width / 2) / 1px;
    out property <float> speaker-y: (speaker.absolute-position.y + speaker.height / 2) / 1px;
    out property <float> audio-x: audio.absolute-position.x / 1px;
    private property <int> previous-level: 100;
    public function set-audio(v:int) {
        if root.level > 0 {root.previous-level=root.level;}
        audio.value=clamp(v,0,100);
        root.volume(root.level);
    }
    VerticalLayout {
        HorizontalLayout { height: 43px; padding-left: 12px; padding-right: 12px; padding-top: 6px; padding-bottom: 6px; spacing: 8px;
            Image {source: @image-url("k.png"); width: 26px; image-fit: contain; }
            Label {text: "Klipra"; font-size: 21px * Typography.scale; font-weight: 600; width: 100px;}
            Rectangle {}
            Btn {label: "Open project"; glyph:"open"; width: 105px; flat:true; tap=>{root.action("project",0);} }
            Btn {label: "Save project"; glyph:"save"; width: 117px; enabled:root.ready; tap=>{root.action("save",0);} }
        }
        HorizontalLayout {spacing: 3px; padding-left: 2px; padding-right: 3px;
            Rectangle {background: #18191a; border-radius: 7px; border-width: 1px; border-color: #363738; horizontal-stretch: 73;
                VerticalLayout {padding: 10px; spacing: 7px;
                    HorizontalLayout {height: 31px; spacing: 6px;
                        Btn {label: "Add video"; glyph:"add"; width: 105px; accent:true; tap=>{root.action("add",0);}}
                        source-box := Rectangle {
                            width:265px;border-radius:6px;border-width:1px;
                            border-color:root.menu-open || source-hit.has-hover || source-keys.has-focus ? #60e7c4 : root.ready ? #47796f : #42464a;
                            background:root.ready ? #20332f : #222427;
                            accessible-role:combobox;accessible-label:"Source video";accessible-value:source-name.text;
                            accessible-enabled:root.ready;accessible-expandable:true;accessible-expanded:root.menu-open;
                            accessible-action-expand=>{root.open-sources();}
                            Glyph {x:9px;width:17px;name:"play";ink:root.ready ? #69f0ca : #99a2aa;}
                            source-name := Label {x:33px;width:parent.width - 66px;font-weight:600;
                                color:root.ready ? #f5fffb : #b6bec2;
                                text:root.current >= 0 && root.current < root.sources.length ? root.sources[root.current] : "Source video";}
                            Glyph {x:parent.width - 27px;width:19px;side:18px;name:root.menu-open ? "more" : "less";ink:root.ready ? #69f0ca : #99a2aa;}
                            source-keys := FocusScope {
                                enabled:root.ready;
                                key-pressed(ev)=>{
                                    if ev.text == Key.Escape || ev.text == Key.Tab {
                                        root.menu-open=false;
                                        if ev.text == Key.Tab {return reject;}
                                    } else if ev.text == Key.Return || ev.text == " " {
                                        if root.menu-open {root.choose-source(root.menu-index);} else {root.open-sources();}
                                    } else if ev.text == Key.DownArrow || ev.text == Key.UpArrow || ev.text == Key.Home || ev.text == Key.End {
                                        if !root.menu-open {root.open-sources();}
                                        root.highlight(ev.text == Key.Home ? 0 : ev.text == Key.End ? root.sources.length - 1 : root.menu-index + (ev.text == Key.DownArrow ? 1 : -1));
                                    } else {return reject;}
                                    return accept;
                                }
                            }
                            source-hit := TouchArea {enabled:root.ready;mouse-cursor:pointer;clicked=>{root.open-sources();}
                                scroll-event(ev)=>{if abs(ev.delta-y) >= 2px {root.choose-source(root.current + (ev.delta-y < 0px ? 1 : -1));}return accept;}}
                        }
                        Btn {glyph:"trash";accessible-label:"Remove source video"; flat:true; width:31px; enabled:root.ready;tap=>{root.action("remove",root.current);}}
                        Rectangle {}
                        Label {text:root.info; color:#bfc0c1; font-size:14px * Typography.scale; horizontal-alignment:right;}
                    }
                    screen := Rectangle {background:#0b0c0d; vertical-stretch:1; clip:true;
                        Image {x:0px;y:0px;width:100%;height:100%;source:root.preview; image-fit:contain;}
                        if !root.ready: VerticalLayout {alignment:center;spacing:10px;
                            Label {text:"Add video";font-size:21px * Typography.scale;font-weight:600;horizontal-alignment:center;}
                            Label {text:"Click to choose a video or drop one here";color:#afb1b4;horizontal-alignment:center;}
                        }
                        TouchArea {mouse-cursor:pointer;clicked=>{root.action(root.ready ? "play" : "add",0);}}
                    }
                    HorizontalLayout {height:30px;spacing:3px;
                        for b[i] in [root.playing ? "pause" : "play","stop","prev","next"]: Btn {width:31px;glyph:b;side:16px;flat:true;enabled:root.ready;tap=>{root.action("control",i);}
                            accessible-label:[root.playing ? "Pause" : "Play","Stop","Previous frame","Next frame"][i];}
                        Rectangle {width:218px;border-radius:5px;border-color:#393c3f;border-width:1px;background:#141618;
                            Label {text:root.clock;font-family:"Consolas";font-size:14px * Typography.scale;horizontal-alignment:center;}
                        }
                        Rectangle {width:8px;}
                        speaker := Btn {glyph:root.level == 0 ? "muted" : "sound";flat:true;width:24px;side:16px;
                            accessible-label:root.level == 0 ? "Unmute" : "Mute";
                            tap=>{root.set-audio(root.level == 0 ? root.previous-level : 0);}
                        }
                        audio := Slider {minimum:0;maximum:100;value:100;width:91px;accessible-label:"Volume";
                            changed(v)=>{root.volume(round(v));}
                            released(v)=>{if round(v) > 0 {root.previous-level=round(v);}}
                        }
                        Rectangle {}
                    }
                    timeline := Rectangle {height:66px;
                        // Keep three distinct targets even for sub-pixel selections.
                        property <length> span: strip.width * (root.hi - root.lo);
                        property <length> reach: max(19px, self.span / 2);
                        property <length> center: strip.x + clamp(strip.width * (root.lo + root.hi) / 2,self.reach,strip.width - self.reach);
                        property <length> left-grip:self.center - self.reach;
                        property <length> right-grip:self.center + self.reach;
                        rail := Rectangle {x:strip.x;y:5px;width:strip.width;height:3px;border-radius:2px;background:#41474b;
                            if root.ready: Rectangle {x:0px;y:0px;width:parent.width * root.pos;height:parent.height;background:#d6a64c;border-radius:2px;}
                            if root.ready: Rectangle {x:parent.width * root.pos - self.width / 2;y:(parent.height - self.height) / 2;
                                width:11px;height:11px;border-radius:6px;background:#ffc04a;border-width:1px;border-color:#ffe197;}
                        }
                        strip := Rectangle {
                            property <int> count:max(1,round(self.width / 45px / max(0.1,root.frame-ratio)));
                            x:10px;width:parent.width - 20px;
                            height:root.frames.length > 0 ? min(48px,self.width / self.count / max(0.1,root.frame-ratio)) : 44px;
                            y:12px + (parent.height - 12px - self.height) / 2; background:#33373a; clip:true;
                            if root.frames.length > 0: Rectangle {
                                for i in strip.count: Image {
                                    source:root.frames[min(root.frames.length - 1,floor(i * root.frames.length / strip.count))];
                                    x:parent.width * i / strip.count;y:0px; width:parent.width / strip.count; height:parent.height;
                                    image-fit:contain;
                                }
                            }
                            Rectangle {x:0px;y:0px;height:parent.height;width:parent.width * root.lo;background:#36495244;}
                            Rectangle {x:parent.width * root.hi;y:0px;height:parent.height;width:parent.width - self.x;background:#36495244;}
                            if root.ready: Rectangle {x:parent.width * root.lo;y:0px;height:parent.height;width:parent.width * (root.hi - root.lo);border-color:#61e8c5;border-width:2px;}
                        }
                        if root.ready: Rectangle {
                            width:clamp(timeline.span - 20px,18px,28px);height:20px;
                            x:timeline.center - self.width / 2;y:strip.y + (strip.height - self.height) / 2;
                            background:#15584f;border-width:1px;border-color:#60e7c4;border-radius:5px;
                            Glyph {name:"move";side:16px;}
                        }
                        for center in [timeline.left-grip,timeline.right-grip]: Rectangle {
                            visible:root.ready;x:center - 9px;y:strip.y - 3px;height:strip.height + 6px;width:18px;background:#60e7c4;border-radius:5px;
                            Glyph {name:"grip";ink:#123b32;}
                        }
                        // One TouchArea owns the entire gesture, including movements outside the strip.
                        hit := TouchArea {
                            enabled:root.ready;
                            property <float> initial;
                            property <float> a;
                            property <float> b;
                            property <int> mode:-1;
                            property <bool> moved-range;
                            property <float> at: (self.mouse-x - strip.x) / strip.width;
                            property <int> target: self.mouse-y < strip.y - 3px ? 0
                                : abs(self.mouse-x - timeline.left-grip) <= 9px ? 1
                                : abs(self.mouse-x - timeline.right-grip) <= 9px ? 2
                                : self.mouse-x > timeline.left-grip && self.mouse-x < timeline.right-grip ? 3 : 0;
                            mouse-cursor:(self.mode < 0 ? self.target : self.mode) == 3 ? move : ew-resize;
                            function apply-position() {
                                let delta = hit.at - hit.initial;
                                if hit.mode == 0 {root.seek(clamp(hit.at,0,1));}
                                else if hit.mode == 1 {root.selection(hit.a + delta,hit.b,1);}
                                else if hit.mode == 2 {root.selection(hit.a,hit.b + delta,2);}
                                else if hit.mode == 3 && (hit.moved-range || abs(delta) * strip.width >= 1px) {
                                    hit.moved-range=true;
                                    root.selection(hit.a + delta,hit.b + delta,3);
                                }
                            }
                            pointer-event(ev)=>{
                                if ev.kind == PointerEventKind.cancel && self.mode >= 0 {
                                    self.mode=-1; root.scrubbing(false);
                                } else if ev.button == PointerEventButton.left && ev.kind == PointerEventKind.down {
                                    self.initial=self.at; self.a=root.lo; self.b=root.hi;
                                    self.mode=self.target; self.moved-range=false;
                                    root.scrubbing(true);
                                    if self.mode == 0 {self.apply-position();}
                                } else if ev.button == PointerEventButton.left && ev.kind == PointerEventKind.up && self.mode >= 0 {
                                    self.apply-position();
                                    if self.mode == 3 && !self.moved-range {root.seek(clamp(self.at,0,1));}
                                    self.mode=-1; root.scrubbing(false);
                                }
                            }
                            moved=>{if self.mode >= 0 {self.apply-position();}}
                        }
                    }
                    HorizontalLayout {height:34px;spacing:8px;
                        for txt[i] in ["Start","End"]: HorizontalLayout {spacing:6px;
                            Label {text:txt;width:i == 0 ? 65px : 32px;color:#d4d7da;}
                            Rectangle {background:#131517;border-radius:6px;border-width:1px;border-color:#404449;width:129px;
                                Label {x:0px;width:103px;text:i == 0 ? root.start-time : root.end-time;horizontal-alignment:center;font-family:"Consolas";font-size:14px * Typography.scale;}
                                TouchArea {x:0px;width:103px;enabled:root.ready;mouse-cursor:pointer;clicked=>{root.action("mark",i);}}
                                Rectangle {x:103px;y:5px;height:parent.height - 10px;width:1px;background:#383b3e;}
                                VerticalLayout {x:104px;width:24px;height:parent.height;
                                    Btn {glyph:"more";accessible-label:txt + " one frame later";side:16px;flat:true;enabled:root.ready;tap=>{root.action("step",i * 2);}}
                                    Btn {glyph:"less";accessible-label:txt + " one frame earlier";side:16px;flat:true;enabled:root.ready;tap=>{root.action("step",i * 2 + 1);}}
                                }
                            }
                        }
                        Rectangle {}
                        Btn {label:"Add clip";glyph:"add";width:111px;enabled:root.ready;tap=>{root.action("clip",0);}}
                    }
                }
            }
            Rectangle {background:#18191a;border-width:1px;border-color:#363738;border-radius:7px;width:27%;
                VerticalLayout {padding:10px;spacing:7px;
                    Label {text:"Clips";font-size:19px * Typography.scale;font-weight:600;height:31px;}
                    Rectangle {height:1px;background:#363738;}
                    ScrollView {vertical-stretch:1;
                        VerticalLayout {spacing:7px;alignment:start;
                            if root.rows.length == 0: Label {text:"Your clips will appear here.";color:#b6babe;height:55px;horizontal-alignment:center;}
                            for r[i] in root.rows: Rectangle {background:#222426;border-radius:7px;border-color:#393c3f;border-width:1px;height:104px;
                                TouchArea {mouse-cursor:pointer;clicked=>{root.action("activate",i);}}
                                VerticalLayout {padding:8px;spacing:4px;
                                    HorizontalLayout {height:24px;spacing:2px;
                                        Label {text:r.title;font-size:14px * Typography.scale;font-weight:600;horizontal-stretch:1;}
                                        for icon[j] in ["up","down","trash"]: Btn {glyph:icon;width:25px;side:15px;flat:true;enabled:j == 0 ? i > 0 : j == 1 ? i + 1 < root.rows.length : true;tap=>{root.action("order",i * 3 + j);}
                                            accessible-label:["Move clip up","Move clip down","Remove clip"][j];}
                                    }
                                    HorizontalLayout {height:42px;spacing:10px;
                                        Image {source:r.thumb;width:75px;image-fit:contain;}
                                        Label {text:r.range;font-family:"Consolas";font-size:15px * Typography.scale;horizontal-stretch:1;}
                                    }
                                    Rectangle {height:14px;
                                        Rectangle {x:0px;y:4px;height:6px;background:#474c50;border-radius:3px;}
                                        Rectangle {x:(parent.width - 9px) * r.left;width:(parent.width - 9px) * (r.right - r.left) + 9px;y:4px;height:6px;background:#60e7c4;
                                            Rectangle {x:0px;y:-4px;width:9px;height:14px;background:#60e7c4;border-radius:3px;}
                                            Rectangle {x:parent.width - 9px;y:-4px;width:9px;height:14px;background:#60e7c4;border-radius:3px;}
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if root.multiple: Toggle {label:"Merge clips";checked <=> root.joined;height:19px;}
                    if root.ready: Rectangle {height:1px;background:#363738;}
                    if root.ready: Label {text:root.summary;font-size:16px * Typography.scale;font-weight:600;height:20px;}
                    if root.draft: Label {text:"Selection not added. Only listed clips are saved.";font-size:13px * Typography.scale;color:#ffc090;height:19px;}
                    if root.trimmed: Label {text:"Lossless cuts may extend to keyframes.";font-size:13px * Typography.scale;color:#c1c3c4;height:17px;}
                    if root.ready: HorizontalLayout {height:37px;spacing:7px;
                        Btn {label:"Save losslessly";glyph:"export";side:17px;accent:true;horizontal-stretch:1;enabled:root.ready && !root.busy;tap=>{root.action("lossless",0);}}
                        Btn {label:"Options…";width:104px;enabled:root.ready && !root.busy;tap=>{root.action("export",0);}}
                    }
                }
            }
        }
        HorizontalLayout {height:24px;padding-left:12px;padding-right:12px;
            Label {text:root.status;color:#bbbdc1;font-size:13px * Typography.scale;}
        }
    }
    if root.menu-open: Rectangle {
        x:0px;y:0px;width:root.width;height:root.height;
        TouchArea {clicked=>{root.menu-open=false;} scroll-event(ev)=>{return accept;}}
        Rectangle {
            x:source-box.absolute-position.x;y:source-box.absolute-position.y + source-box.height + 4px;
            width:max(340px,source-box.width);height:root.visible-items * root.item-height + 10px;
            background:#212729;border-width:1px;border-color:#537a70;border-radius:7px;
            ScrollView {
                x:5px;y:5px;width:parent.width - 10px;height:parent.height - 10px;
                content-y <=> root.menu-offset;
                horizontal-scrollbar-policy:always-off;
                VerticalLayout {alignment:start;
                    for value[i] in root.sources: Rectangle {
                        height:root.item-height;border-radius:4px;
                        background:i == root.current ? #235347 : hover.has-hover ? #3b474b : root.menu-index == i ? #303e41 : transparent;
                        border-width:root.menu-index == i && i != root.current ? 1px : 0px;border-color:#66daba;
                        accessible-role:list-item;accessible-label:i == root.current ? "Selected, " + value : value;
                        if i == root.current: Glyph {x:8px;width:17px;side:16px;name:"tick";ink:#76f6d5;}
                        Label {x:31px;width:parent.width - 43px;text:value;font-weight:i == root.current ? 600 : 400;color:i == root.current ? #c6ffef : #f1f3f5;}
                        hover := TouchArea {mouse-cursor:pointer;clicked=>{root.choose-source(i);}}
                    }
                }
            }
        }
    }
    if root.export-open: Rectangle {
        x:0px;y:0px;width:root.width;height:root.height;background:#050709ac;
        TouchArea {scroll-event(event)=>{return accept;}}
        Rectangle {
            width:570px;height:root.options ? (root.multiple ? 441px : 405px) : root.busy ? 268px : root.done ? 225px + (root.saved-ranges.length > 0 ? 59px + min(6,root.saved-ranges.length) * 29px : 0px) : 290px;
            border-radius:12px;border-width:1px;border-color:#494f52;background:#1a1c1e;
            VerticalLayout {padding:20px;spacing:8px;
                Label {text:root.done ? (root.direct ? "Saved losslessly" : "Export complete") : root.busy ? (root.cancelling ? "Cancelling export…" : root.direct ? "Saving losslessly…" : "Exporting video…") : root.direct ? "Lossless export failed" : "Export options";
                    height:26px;font-size:21px * Typography.scale;font-weight:600;}
                Rectangle {height:36px;border-radius:6px;background:#1e3632;
                    Label {x:11px;width:parent.width - 22px;text:root.export-scope;color:#8cebd3;font-weight:600;}
                }
                if root.done && root.saved-ranges.length > 0: VerticalLayout {spacing:4px;
                    Label {text:"Cuts were extended to keyframes. Your original selections are unchanged.";height:23px;color:#e3c88e;}
                    HorizontalLayout {height:20px;spacing:8px;
                        Label {text:"Clip";width:57px;color:#b7bec2;}
                        Label {text:"Selected range";width:220px;color:#b7bec2;}
                        Label {text:"Exported range";font-weight:600;}
                    }
                    ScrollView {height:min(6,root.saved-ranges.length) * 29px;horizontal-scrollbar-policy:always-off;
                        VerticalLayout {alignment:start;
                            for r[i] in root.saved-ranges: Rectangle {height:29px;background:Math.mod(i,2) == 0 ? #222629 : transparent;
                                HorizontalLayout {spacing:8px;
                                    Label {text:r.number;width:57px;horizontal-alignment:center;}
                                    Label {text:r.selected;width:220px;color:#cbd0d5;font-family:"Consolas";}
                                    Label {text:r.saved;color:#82f0d2;font-family:"Consolas";}
                                }
                            }
                        }
                    }
                }
                if root.phase == ExportPhase.failed: Label {text:root.export-note;color:#ffa58c;wrap:word-wrap;height:58px;}
                if root.options: VerticalLayout {spacing:6px;
                    Choice {caption:"File format";choices:["MP4","MKV","MOV"];active:root.container;select(i)=>{root.action("format",i);}}
                    Choice {caption:"Cut mode";choices:["Exact","Lossless"];active:root.exact ? 0 : 1;
                        select(i)=>{root.exact=i == 0;}}
                    Label {text:root.exact ? "Klipra copies compatible video and re-encodes only when needed." : "Cuts may extend to the previous and next keyframes.";color:#acb6bd;height:20px;}
                    Choice {caption:"Quality";choices:["Normal","High"];active:root.exact ? (root.high ? 1 : 0) : -1;enabled:root.exact;select(i)=>{root.high=i == 1;}}
                    Choice {caption:"Resolution";choices:["Auto","720p","1080p"];active:root.exact ? root.resolution : -1;enabled:root.exact;select(i)=>{root.resolution=i;}}
                    if root.multiple: Choice {caption:"Output";choices:["Single file","Separate files"];active:root.joined ? 0 : 1;select(i)=>{root.joined=i == 0;}}
                    HorizontalLayout {height:30px;spacing:5px;
                        Label {text:"Save to";width:120px;color:#c5cbd0;}
                        Rectangle {background:#121416;border-radius:6px;border-color:#393d40;border-width:1px;horizontal-stretch:1;
                            accessible-role:text;accessible-label:root.destination;
                            Label {x:9px;width:parent.width - 18px - tail.width;text:root.output-folder;font-size:13px * Typography.scale;color:#c5cbd0;}
                            tail := Label {x:9px + min(folder-width.preferred-width,parent.width - 18px - self.width);width:min(self.preferred-width,parent.width - 18px);text:root.output-name;font-size:13px * Typography.scale;}
                            folder-width := Label {visible:false;text:root.output-folder;font-size:13px * Typography.scale;}
                            path-hover := TouchArea {}
                            if path-hover.has-hover: Rectangle {x:-125px;y:-self.height - 4px;width:530px;height:full.preferred-height + 16px;
                                background:#2b3033;border-radius:5px;border-color:#596268;border-width:1px;
                                full := Label {x:9px;width:parent.width - 18px;text:root.destination;wrap:char-wrap;font-size:13px * Typography.scale;}
                            }
                        }
                        Btn {label:"Browse";width:74px;tap=>{root.action("browse",0);}}
                    }
                }
                if root.busy: VerticalLayout {spacing:7px;
                    Label {text:root.cancelling ? "Removing temporary files…" : root.progress == 0 ? "Preparing…" : root.progress + "%"; height:21px;}
                    Rectangle {height:5px;border-radius:3px;background:#3a4244;
                        Rectangle {x:0px;width:parent.width * root.progress / 100;background:#60e7c4;border-radius:3px;}
                    }
                }
                if !root.options: HorizontalLayout {height:56px;spacing:9px;
                    Rectangle {background:#121416;border-radius:6px;border-color:#393d40;border-width:1px;horizontal-stretch:1;
                        Label {x:10px;width:parent.width - 20px;text:root.destination;wrap:char-wrap; font-size:13px * Typography.scale;}
                    }
                }
                if root.options: Label {text:root.export-note == "" ? (root.rows.length > 1 && !root.joined ? "Files are numbered. Existing files will not be overwritten." : "Existing files will not be overwritten.") : root.export-note;
                    color:root.export-note == "" ? #b7bec2 : #ffa58c;wrap:word-wrap;height:36px;}
                HorizontalLayout {height:35px;spacing:8px;
                    Rectangle {}
                    Btn {label:root.done || (root.direct && !root.busy) ? "Close" : "Cancel";enabled:!root.cancelling;width:92px;tap=>{root.action("dismiss",0);}}
                    if root.done: Btn {label:root.rows.length > 1 && !root.joined ? "Open first file" : "Open file";width:120px;tap=>{root.action("file",0);}}
                    if !root.busy: Btn {label:root.done ? "Open folder" : root.direct ? "Options…" : "Start export";glyph:root.done ? "open" : "export";accent:true;width:148px;tap=>{root.action(root.done ? "folder" : root.direct ? "options" : "start",0);}}
                }
            }
        }
    }
}
}
