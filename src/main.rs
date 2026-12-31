use disargency::{Note, Vault, wav};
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
ui.small("Evaluation build    /    Use synthetic data only    •    No automated clinical decisions");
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
let Some(v)=&mut self.vault else{
let cover=self.cover.get_or_insert_with(||{let im=image::load_from_memory(include_bytes!("../assets/field.png")).unwrap().to_rgba8(); ctx.load_texture("field",egui::ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],&im),Default::default())});ui.add(egui::Image::new(&*cover).fit_to_exact_size(egui::vec2(w-62.,(w-62.)/cover.aspect_ratio())).corner_radius(10.));
ui.heading("Your field notebook");
ui.label("Open the encrypted notebook on this device. Keep your passphrase safe. There is no recovery service.");
ui.label("Workspace passphrase   ·   12+ characters");
let r=ui.add(TextEdit::singleline(&mut self.pass).password(true));
let new=!std::path::Path::new("field.sqlite").exists();
if button(ui,if new{"Create notebook"}else{"Unlock notebook"})||(r.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter))){
match Vault::unlock("field.sqlite",&self.pass){
Ok(v)=>{self.vault=Some(v);self.pass.clear();self.status.clear()}
Err(e)=>self.status=e.to_string()
}}
return};

match self.tab{
0=>{
ui.heading("New encounter");
ui.label("Use a safe landmark and omit names. Verify details with the person.");
ui.collapsing("Voice capture   /   Microphone or WAV",|ui|{
ui.label("Mono PCM16 • 16 kHz • up to 2 minutes. Original file stays on disk.");
input(ui,"File path",&mut self.audio);
input(ui,"Language code   /   leave blank for automatic detection",&mut self.lang);
ui.checkbox(&mut self.consent,"Permission to process this recording");
ui.checkbox(&mut self.cluster,"Estimate anonymous speakers in WAV • requires extras and consent");
if self.consent && self.job.is_none() && self.recording.is_none() && ui.button("Record microphone • up to 30 s").clicked(){
match start_mic(){Ok(c)=>{self.recording=Some(c);self.status="Recording locally…".into()},Err(e)=>self.status=e.to_string()}
}
if self.recording.is_none()&&self.job.is_none()&&ui.add_enabled(self.consent,egui::Button::new("Transcribe locally")).clicked(){
let (a,l)=(self.audio.clone(),self.lang.clone());
let cluster=self.cluster;
self.job=Some(std::thread::spawn(move||{
let text=wav(&a,&l)?;
if cluster {language("speakers",&a,&text)} else {Ok(text)}
}));
self.status="Listening locally…".into();
}
});
if let Some(c)=&mut self.recording{
ctx.request_repaint_after(std::time::Duration::from_millis(200));
if !self.consent{self.recording=None;self.status="Recording discarded".into();}
else if c.child.try_wait().ok().flatten().is_some() || ui.button("Stop and transcribe").clicked(){
let mut c=self.recording.take().unwrap();
let _=c.child.kill();
let lang=self.lang.clone();
self.job=Some(std::thread::spawn(move||{
let data=c.reader.take().unwrap().join().map_err(|_|anyhow::anyhow!("Recording interrupted"))??;
anyhow::ensure!(!data.is_empty(),"No microphone input. Check PulseAudio and FFmpeg.");
let samples=data.chunks_exact(2).map(|s|i16::from_le_bytes([s[0],s[1]]) as f32/32768.).collect::<Vec<_>>();
disargency::transcribe("models".as_ref(),&samples,&lang)
}));
self.status="Transcribing…".into();
}
}
if let Some(j)=&self.job{
ctx.request_repaint_after(std::time::Duration::from_millis(100));
if j.is_finished(){
match self.job.take().unwrap().join().unwrap_or_else(|_|Err(anyhow::anyhow!("Speech engine stopped"))){
Ok(s)=>{self.note.turns+=&s;self.note.reviewed=false;self.status="Draft ready. Check language, negations and locations.".into()}
Err(e)=>self.status=e.to_string()
}}
}
let n=&mut self.note;
ui.strong("Conversation");ui.small("Label speakers and check the transcript before saving.");
let mut changed=ui.add(TextEdit::multiline(&mut n.turns).desired_rows(3)).changed();
if self.job.is_none()&&self.recording.is_none()&&!n.turns.trim().is_empty()&&ui.button("Translate English to Spanish • requires extras").clicked(){
let text=n.turns.clone();
self.job=Some(std::thread::spawn(move||language("translate","",&text)));
self.status="Translating on device…".into();
}
changed|=input(ui,"Reported symptoms or needs *",&mut n.concern);
changed|=input(ui,"Safe meeting point",&mut n.location);
changed|=input(ui,"Requested next action",&mut n.action);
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
ui.group(|ui|{ui.colored_label(TEAL,format!("{}   /   {}",&e.id[..10],timestamp(e.time)));ui.label(details);});
}
}
}}
}
2=>{
ui.heading("Offline phrasebook");
ui.label("Select a language and show the phrase. Verify meaning with an interpreter.");
ui.horizontal_wrapped(|ui|{for (i,l) in ["Español","Italiano","Português","Français","Deutsch"].iter().enumerate(){ui.selectable_value(&mut self.language,i,*l);}});
for row in include_str!("../assets/phrases.tsv").lines(){
let cells:Vec<_>=row.split('\t').collect();
ui.separator();ui.label(cells[0]);ui.colored_label(TEAL,RichText::new(cells[self.language+1]).size(20.).strong());
}
}
_=>{
ui.heading("Encrypted handoff");
ui.label("Export includes every saved note. Confirm permission for all records first. Share the transfer passphrase separately. Import merges unique notes.");
input(ui,"Bundle path   /   use a new file for export",&mut self.path);
ui.label("Transfer passphrase   /   12+ characters");
ui.add(TextEdit::singleline(&mut self.secret).password(true));
if button(ui,"Export all notes"){self.status=v.export(self.path.as_ref(),&self.secret).map(|_|"Bundle written. Delivery unconfirmed.".into()).unwrap_or_else(|e|e.to_string());self.secret.clear()}
if button(ui,"Import bundle"){self.status=v.import(self.path.as_ref(),&self.secret).map(|n|format!("{n} new notes")).unwrap_or_else(|e|e.to_string());self.secret.clear()}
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
    eframe::run_native(
        "DISARGENCY",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1040., 900.])
                .with_min_inner_size([410., 600.]),
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            cc.egui_ctx.style_mut(|s| {
                s.visuals.override_text_color = Some(INK);
                s.visuals.extreme_bg_color = Color32::from_rgb(244, 248, 248);
                s.visuals.selection.bg_fill = TEAL;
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

struct Mic {
    child: std::process::Child,
    reader: Option<std::thread::JoinHandle<std::io::Result<Vec<u8>>>>,
}
impl Drop for Mic {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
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
