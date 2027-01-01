#![cfg_attr(windows, windows_subsystem = "windows")]
use disargency::{Note, Vault};
#[cfg(windows)]
mod win_mic;
#[cfg(windows)]
use win_mic::{Mic, start_mic};
mod text_layout;

fn data_dir() -> std::path::PathBuf {
    #[cfg(windows)]
    {
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("Local AppData"))
            .join("DISARGENCY")
    }
    #[cfg(not(windows))]
    {
        std::path::PathBuf::from(".")
    }
}

use eframe::egui::{self, Color32, RichText, TextEdit};
const TEAL: Color32 = Color32::from_rgb(0, 102, 94);
const INK: Color32 = Color32::from_rgb(17, 44, 57);
#[derive(Default)]
struct Field {
    cover: Option<egui::TextureHandle>,
    vault: Option<Vault>,
    pass: String,
    note: Note,
    tab: usize,
    status: String,
    path: String,
    secret: String,
    audio: String,
    lang: String,
    consent: bool,
    pack: String,
    speech_pack: String,
    installing: Option<std::thread::JoinHandle<anyhow::Result<String>>>,
    url: String,
    token: String,
    share: bool,
    sync_job: Option<std::thread::JoinHandle<anyhow::Result<usize>>>,
    rtl: text_layout::Layout,
    cluster: bool,
    query: String,
    idle: f64,
    language: usize,
    recording: Option<Mic>,
    job: Option<std::thread::JoinHandle<anyhow::Result<String>>>,
}
fn button(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
            .fill(TEAL)
            .min_size(egui::vec2(145., 40.)),
    )
    .clicked()
}
fn input(ui: &mut egui::Ui, label: &str, v: &mut String) -> bool {
    ui.label(RichText::new(label).strong());
    ui.text_edit_singleline(v).changed()
}
impl eframe::App for Field {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.recording.is_some() {
            self.tab = 0;
        }
        let now = ctx.input(|i| i.time);
        if ctx.input(|i| !i.events.is_empty()) {
            self.idle = now;
        }
        if self.vault.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_secs(5));
            if now - self.idle > 300. {
                *self = Self::default();
                self.status = "Locked after 5 minutes of inactivity".into();
            }
        }
        let wide = ctx.screen_rect().width() > 720.;
        let panel = egui::Frame::new().fill(INK).inner_margin(20);
        let nav = |ui: &mut egui::Ui| {
            ui.visuals_mut().override_text_color = Some(Color32::WHITE);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(30., 32.), egui::Sense::hover());
                for (i, h) in [7., 17., 29., 16., 9.].iter().enumerate() {
                    let c = rect.left_center() + egui::vec2(3. + i as f32 * 6., 0.);
                    ui.painter().rect_filled(
                        egui::Rect::from_center_size(c, egui::vec2(3.5, *h)),
                        2.,
                        Color32::from_rgb(94, 226, 185),
                    );
                }
                ui.label(
                    RichText::new("DISARGENCY")
                        .strong()
                        .color(Color32::WHITE)
                        .size(19.),
                );
            });
            ui.add_space(14.);
            ui.label(
                RichText::new("•   OFFLINE    /    LOCAL")
                    .size(11.)
                    .color(Color32::from_rgb(103, 233, 193)),
            );
            if self.vault.is_some() {
                ui.add_space(24.);
                for (i, t) in ["New encounter", "Notebook", "Phrasebook", "Handoff"]
                    .iter()
                    .enumerate()
                {
                    let fill = if i == self.tab { TEAL } else { INK };
                    let btn =
                        egui::Button::new(RichText::new(format!("0{}     {}", i + 1, t)).size(15.))
                            .fill(fill)
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(8.);
                    if ui.add_sized([176., 42.], btn).clicked() {
                        self.tab = i;
                        self.status.clear();
                    }
                }
                ui.add_space(24.);
                if ui
                    .button(RichText::new("Lock and clear draft").color(INK))
                    .clicked()
                {
                    *self = Self::default();
                }
            }
        };
        if wide {
            egui::SidePanel::left("nav")
                .exact_width(218.)
                .resizable(false)
                .frame(panel)
                .show(ctx, nav);
        } else {
            egui::TopBottomPanel::top("nav")
                .frame(panel)
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(nav);
                });
        }
        egui::TopBottomPanel::bottom("info").frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(12)).show(ctx,|ui|{
if !self.status.is_empty(){ui.colored_label(TEAL,RichText::new(&self.status).strong());}
ui.small("Offline notebook    /    Confirm names, numbers and locations    •    No diagnosis or emergency dispatch");
});
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(240,246,245)).inner_margin(20)).show(ctx,|ui|{
egui::ScrollArea::vertical().show(ui,|ui|{
let w=ui.available_width().min(660.);
ui.horizontal(|ui|{
ui.add_space(((ui.available_width()-w)/2.).max(0.));
egui::Frame::new().fill(Color32::WHITE).corner_radius(16.).inner_margin(24).show(ui,|ui|{
ui.vertical(|ui|{
ui.set_width(w-60.);ui.spacing_mut().item_spacing.y=10.;ui.spacing_mut().interact_size.y=33.;ui.spacing_mut().text_edit_width=w-68.;
ui.colored_label(TEAL,RichText::new(if self.vault.is_none(){"FIELD OPERATIONS    /    SECURE ACCESS"}else{["INTAKE    /    01","RECORDS    /    02","LANGUAGES    /    03","TRANSFER    /    04"][self.tab]}).strong().size(12.));
if let Some(job)=&self.sync_job{
    ctx.request_repaint_after(std::time::Duration::from_millis(150));
    if job.is_finished(){
        self.status=match self.sync_job.take().unwrap().join(){
            Ok(Ok(n))=>format!("Server accepted the snapshot. {n} new records imported."),
            Ok(Err(e))=>e.to_string(),Err(_)=>"Sync stopped".into()
        };
    }else{ui.spinner();ui.label("Exchanging encrypted notes…");return;}
}
let Some(v)=&mut self.vault else{
let cover=self.cover.get_or_insert_with(||{let im=image::load_from_memory(include_bytes!("../assets/field.png")).unwrap().to_rgba8(); ctx.load_texture("field",egui::ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],&im),Default::default())});ui.add(egui::Image::new(&*cover).fit_to_exact_size(egui::vec2(w-62.,(w-62.)/cover.aspect_ratio())).corner_radius(10.));
ui.heading("Your field notebook");
ui.label("Open the encrypted notebook on this device. Keep your passphrase safe. There is no recovery service.");
ui.label("Workspace passphrase   ·   12+ characters");
let r=ui.add(TextEdit::singleline(&mut self.pass).password(true));
let new=!data_dir().join("field.sqlite").exists();
if button(ui,if new{"Create notebook"}else{"Unlock notebook"})||(r.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter))){
match Vault::unlock(data_dir().join("field.sqlite"),&self.pass){
Ok(v)=>{self.vault=Some(v);self.pass.clear();self.status.clear()}
Err(e)=>self.status=e.to_string()
}}
return};

match self.tab{
0=>{
ui.heading("New encounter");
ui.label("Use a safe landmark and omit names. Verify details with the person.");
ui.strong("Transcription language");
ui.horizontal_wrapped(|ui|{
for (code,label) in [("","Auto"),("ur","Urdu"),("en","English"),("ar","Arabic"),("es","ES"),("it","IT"),("pt","PT"),("fr","FR"),("de","DE")]{
ui.selectable_value(&mut self.lang,code.to_string(),RichText::new(label).color(INK));
}
});
ui.small("Record one language per clip. Select Urdu directly for Urdu script.");
if let Some(job)=&self.installing{
ctx.request_repaint_after(std::time::Duration::from_millis(200));
if job.is_finished(){self.status=match self.installing.take().unwrap().join(){Ok(Ok(m))=>m,Ok(Err(e))=>e.to_string(),Err(_)=>"Language installation failed".into()};}
else{ui.spinner();ui.label("Checking language pack…");}
}else if matches!(self.lang.as_str(),"ar"|"fr"|"de"){
let filename=if self.lang=="ar"{"ar.tzf"}else{"fr-de.tzf"};
if !std::path::Path::new("models").join(filename).exists(){
ui.label(format!("Install {filename}.gz once to use this language offline."));
let online=ui.button("Download speech pack from GitHub").clicked();
input(ui,"Or enter the local .tzf.gz path",&mut self.speech_pack);
if online || ui.button("Import local pack").clicked(){
let (path,lang)=(self.speech_pack.clone(),self.lang.clone());
self.installing=Some(std::thread::spawn(move||disargency::packs::install("models".as_ref(),if online{None}else{Some(path.as_ref())},&lang)));
}
}
}
ui.collapsing("Voice capture   /   Microphone or WAV",|ui|{
ui.label("Mono PCM16 • 16 kHz • up to 2 minutes. Original file stays on disk.");
input(ui,"File path",&mut self.audio);

ui.checkbox(&mut self.consent,"Permission to process this recording");
ui.checkbox(&mut self.cluster,"Estimate voice groups with permission • may be inaccurate");
if self.consent && self.job.is_none() && self.recording.is_none() && ui.button("Record microphone • up to 30 s").clicked(){
match start_mic(){Ok(c)=>{self.recording=Some(c);self.status="Recording locally…".into()},Err(e)=>self.status=e.to_string()}
}
if self.recording.is_none()&&self.job.is_none()&&ui.add_enabled(self.consent,egui::Button::new("Transcribe locally")).clicked(){
let (a,l)=(self.audio.clone(),self.lang.clone());
let cluster=self.cluster;
self.job=Some(std::thread::spawn(move||{
#[cfg(not(windows))]
if cluster && std::path::Path::new(".venv/bin/python").exists() && std::path::Path::new("models/speaker.onnx").exists(){
return language("speakers",&a,&disargency::wav(&a,&l)?);
}
disargency::wav_at("models".as_ref(),a.as_ref(),&l,cluster)
}));
self.status="Listening locally…".into();
}
});
if let Some(c)=&mut self.recording{
ctx.request_repaint_after(std::time::Duration::from_millis(200));
if !self.consent{self.recording=None;self.status="Recording discarded".into();}
else if c.finished() || ui.button("Stop and transcribe").clicked(){
let data=self.recording.take().unwrap().finish();
let group=self.cluster;
let lang=self.lang.clone();
self.job=Some(std::thread::spawn(move||{
let data=data?;
anyhow::ensure!(!data.is_empty(),"No microphone input. Check recording permissions.");
let samples=data.chunks_exact(2).map(|s|i16::from_le_bytes([s[0],s[1]]) as f32/32768.).collect::<Vec<_>>();
disargency::transcribe_clip("models".as_ref(),&samples,&lang,group)
}));
self.status="Transcribing…".into();
}
}
if let Some(j)=&self.job{
ctx.request_repaint_after(std::time::Duration::from_millis(100));
if j.is_finished(){
match self.job.take().unwrap().join().unwrap_or_else(|_|Err(anyhow::anyhow!("Speech engine stopped"))){
Ok(s)=>{self.note.turns+=&s;self.note.reviewed=false;self.status="Draft ready. Confirm names, numbers, negations and locations.".into()}
Err(e)=>self.status=e.to_string()
}}
}
let n=&mut self.note;
ui.strong("Conversation");ui.small("Label speakers and check the transcript before saving.");
let mut changed=false;
if text_layout::needs_shaping(&n.turns){
self.rtl.show(ui,&n.turns);
ui.collapsing("Edit original text",|ui|{changed=ui.add(TextEdit::multiline(&mut n.turns).desired_rows(3)).changed();});
}else{changed=ui.add(TextEdit::multiline(&mut n.turns).desired_rows(3)).changed();}
if self.job.is_none()&&self.recording.is_none()&&!n.turns.trim().is_empty()&&ui.button("Translate English to Spanish").clicked(){
let text=n.turns.clone();
let path=self.pack.clone();
self.job=Some(std::thread::spawn(move||{
#[cfg(not(windows))]
if path.is_empty() && std::path::Path::new(".venv/bin/python").exists(){return language("translate","",&text);}
let path=if path.is_empty(){data_dir().join("en_es.argosmodel")}else{path.into()};
Ok(format!("\n[ES • review] {}\n",disargency::translate::translate(&path,&text)?))
}));
self.status="Translating on device…".into();
}
changed|=input(ui,"Reported symptoms or needs *",&mut n.concern);
changed|=input(ui,"Safe meeting point",&mut n.location);
changed|=input(ui,"Requested next action",&mut n.action);
for field in [&n.concern,&n.location,&n.action]{if text_layout::needs_shaping(field){self.rtl.show(ui,field);}}
if changed{n.reviewed=false}
ui.checkbox(&mut n.reviewed,"I verified the details and have consent to store them.");
if self.recording.is_none()&&self.job.is_none()&&button(ui,"Save locally"){
match v.save(n.clone()){
Ok(id)=>{self.status=format!("Saved  /  {}",&id[..10]);*n=Note::default();self.consent=false;self.audio.clear();self.lang.clear();self.cluster=false}
Err(e)=>self.status=e.to_string()
}}
}
1=>{
ui.heading("Local notebook");
input(ui,"Search notes or references",&mut self.query);
match v.list(){Err(e)=>self.status=e.to_string(),Ok(rows)=>{
ui.label(format!("{} saved on this device",rows.len()));
for e in rows{
let n=e.note;
let details=format!("{}\nMeeting point: {}\nNext action: {}\n{}",&n.concern,n.location,n.action,n.turns);
if format!("{} {details}",e.id).to_lowercase().contains(&self.query.to_lowercase()){
ui.group(|ui|{ui.colored_label(TEAL,format!("{}   /   {}",&e.id[..10],timestamp(e.time)));if text_layout::needs_shaping(&details){self.rtl.show(ui,&details);}else{ui.label(details);}});
}
}
}}
}
2=>{
ui.heading("Offline phrasebook");
ui.collapsing("Optional English to Spanish model",|ui|{
input(ui,"Path to translate-en_es-1_0.argosmodel",&mut self.pack);
});
ui.label("Select a language and show the phrase. Verify meaning with an interpreter.");
ui.horizontal_wrapped(|ui|{for (i,l) in ["Urdu","Arabic","Español","Italiano","Português","Français","Deutsch"].iter().enumerate(){ui.selectable_value(&mut self.language,i,RichText::new(*l).color(INK));}});
for row in include_str!("../assets/phrases.tsv").lines(){
let cells:Vec<_>=row.split('\t').collect();
ui.separator();ui.label(cells[0]);let phrase=cells[self.language+1];if self.language<2{self.rtl.show(ui,phrase);}else{ui.colored_label(TEAL,RichText::new(phrase).size(20.).strong());}
}
}
_=>{
ui.heading("Encrypted handoff");
ui.label("Export includes every saved note. Confirm permission for all records first. Share the transfer passphrase separately. Import merges unique notes.");
input(ui,"Bundle path   /   use a new file for export",&mut self.path);
ui.label("Transfer passphrase   /   12+ characters");
ui.add(TextEdit::singleline(&mut self.secret).password(true));
ui.checkbox(&mut self.share,"I have permission to share all saved notes.");
if self.share && button(ui,"Export all notes"){self.share=false;self.status=v.export(self.path.as_ref(),&self.secret).map(|_|"Bundle written. Delivery unconfirmed.".into()).unwrap_or_else(|e|e.to_string());self.secret.clear()}
ui.collapsing("HTTPS sync",|ui|{
input(ui,"Dedicated HTTPS object URL",&mut self.url);
ui.label("Device token");ui.add(TextEdit::singleline(&mut self.token).password(true));
if self.share && button(ui,"Sync all notes"){
    let (url,token,key)=(self.url.clone(),std::mem::take(&mut self.token),std::mem::take(&mut self.secret));
    self.share=false;
    let db=v.fork();
    self.sync_job=Some(std::thread::spawn(move||db?.sync(&url,&token,&key)));
    self.status="Syncing. Locking hides the notebook but does not cancel a transfer.".into();
}
});
if button(ui,"Import bundle"){self.share=false;self.status=v.import(self.path.as_ref(),&self.secret).map(|n|format!("{n} new notes")).unwrap_or_else(|e|e.to_string());self.secret.clear()}
}
}
});
});
});
});
});
    }
}
fn main() -> eframe::Result {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().expect("Application path");
        std::env::set_current_dir(exe.parent().unwrap()).expect("Install folder");
        std::fs::create_dir_all(data_dir()).expect("Create notebook folder");
    }
    eframe::run_native(
        "DISARGENCY",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1040., 900.])
                .with_min_inner_size([410., 600.]),
            ..Default::default()
        },
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "Naskh".into(),
                egui::FontData::from_static(include_bytes!(
                    "../assets/NotoNaskhArabic-Regular.ttf"
                ))
                .into(),
            );
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .push("Naskh".into());
            cc.egui_ctx.set_fonts(fonts);
            cc.egui_ctx.set_theme(egui::Theme::Light);
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            cc.egui_ctx.style_mut(|s| {
                s.visuals.override_text_color = Some(INK);
                s.visuals.extreme_bg_color = Color32::from_rgb(244, 248, 248);
                s.visuals.selection.bg_fill = Color32::from_rgb(150, 224, 199);
                s.visuals.widgets.inactive.bg_fill = Color32::from_rgb(226, 239, 236);
                s.visuals.widgets.inactive.bg_stroke =
                    egui::Stroke::new(1_f32, Color32::from_rgb(194, 214, 213));
                for t in [egui::TextStyle::Body, egui::TextStyle::Button] {
                    s.text_styles.insert(t, egui::FontId::proportional(15.));
                }
                s.text_styles
                    .insert(egui::TextStyle::Heading, egui::FontId::proportional(29.));
            });
            Ok(Box::new(Field::default()))
        }),
    )
}

#[cfg(not(windows))]
struct Mic {
    child: std::process::Child,
    reader: Option<std::thread::JoinHandle<std::io::Result<Vec<u8>>>>,
}
#[cfg(not(windows))]
impl Drop for Mic {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
#[cfg(not(windows))]
fn start_mic() -> anyhow::Result<Mic> {
    use std::{
        io::Read,
        process::{Command, Stdio},
    };
    let mut child = Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-f",
            "pulse",
            "-i",
            "default",
            "-t",
            "30",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-f",
            "s16le",
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| anyhow::anyhow!("Install FFmpeg with PulseAudio support: {e}"))?;
    let mut pipe = child.stdout.take().unwrap();
    let reader = Some(std::thread::spawn(move || {
        let mut data = vec![];
        pipe.read_to_end(&mut data)?;
        Ok(data)
    }));
    Ok(Mic { child, reader })
}

#[cfg(not(windows))]
fn language(mode: &str, file: &str, text: &str) -> anyhow::Result<String> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut child = Command::new(".venv/bin/python")
        .args([
            "-I",
            "-c",
            include_str!("../scripts/language.py"),
            mode,
            file,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| anyhow::anyhow!("Run bash scripts/install-extras.sh first"))?;
    child.stdin.take().unwrap().write_all(text.as_bytes())?;
    let output = child.wait_with_output()?;
    anyhow::ensure!(
        output.status.success(),
        "Local language tool failed. Check extras or shorten the passage."
    );
    Ok(String::from_utf8(output.stdout)?)
}

fn timestamp(seconds: u64) -> String {
    chrono::DateTime::from_timestamp(seconds as i64, 0)
        .map(|t| t.format("%d %b %Y · %H:%M UTC").to_string())
        .unwrap_or_else(|| "Unknown time".into())
}

#[cfg(not(windows))]
impl Mic {
    fn finished(&mut self) -> bool {
        self.child.try_wait().ok().flatten().is_some()
    }
    fn finish(mut self) -> anyhow::Result<Vec<u8>> {
        let _ = self.child.kill();
        Ok(self
            .reader
            .take()
            .unwrap()
            .join()
            .map_err(|_| anyhow::anyhow!("Recording interrupted"))??)
    }
}
