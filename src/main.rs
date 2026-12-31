use disargency::{Note, Vault, wav};
use eframe::egui::{self, Color32, RichText, TextEdit};
const TEAL: Color32 = Color32::from_rgb(0, 102, 94);
const INK: Color32 = Color32::from_rgb(17, 44, 57);
#[derive(Default)]
struct Field {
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
    query: String,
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
        egui::TopBottomPanel::top("brand")
            .frame(egui::Frame::new().fill(INK).inner_margin(18))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("✚  DISARGENCY")
                            .strong()
                            .size(21.)
                            .color(Color32::WHITE),
                    );
                    ui.label(RichText::new("   /   FIELD NOTES").color(Color32::LIGHT_GRAY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.vault.is_some() && ui.button("Lock & clear draft").clicked() {
                            *self = Self::default()
                        }
                        ui.colored_label(Color32::from_rgb(119, 231, 193), "●  Offline");
                    });
                });
            });
        egui::TopBottomPanel::bottom("info").show(ctx,|ui|{
ui.add_space(6.);ui.colored_label(TEAL,&self.status);
ui.small("Prototype   /   Synthetic data only   •   No diagnosis or automatic priority assignment");ui.add_space(5.);
});
        egui::CentralPanel::default().show(ctx,|ui|{
egui::ScrollArea::vertical().show(ui,|ui|{
let w=ui.available_width().min(680.);
ui.horizontal(|ui|{
ui.add_space(((ui.available_width()-w)/2.).max(0.));
ui.vertical(|ui|{
ui.set_width(w-10.);ui.spacing_mut().item_spacing.y=10.;ui.spacing_mut().interact_size.y=32.;ui.spacing_mut().text_edit_width=w-24.;
ui.add_space(20.);
let Some(v)=&mut self.vault else{
ui.heading("Field workspace");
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
ui.horizontal_wrapped(|ui|{for (i,t) in ["New encounter","Notebook","Handoff"].iter().enumerate(){ui.selectable_value(&mut self.tab,i,*t);}});
ui.separator();
match self.tab{
0=>{
ui.heading("Record a concern");
ui.label("Use a safe landmark and omit names. Verify details with the person.");
ui.collapsing("Voice notes   /   Import WAV",|ui|{
ui.label("Mono PCM16 • 16 kHz • up to 2 minutes. Original file stays on disk.");
input(ui,"File path",&mut self.audio);
input(ui,"Language code   /   leave blank for automatic detection",&mut self.lang);
ui.checkbox(&mut self.consent,"Permission to process this recording");
if self.job.is_none()&&ui.add_enabled(self.consent,egui::Button::new("Transcribe locally")).clicked(){
let (a,l)=(self.audio.clone(),self.lang.clone());
self.job=Some(std::thread::spawn(move||wav(&a,&l)));
self.status="Listening locally…".into();
}
});
if let Some(j)=&self.job{
ctx.request_repaint_after(std::time::Duration::from_millis(100));
if j.is_finished(){
match self.job.take().unwrap().join().unwrap_or_else(|_|Err(anyhow::anyhow!("Speech engine stopped"))){
Ok(s)=>{self.note.turns+=&s;self.note.reviewed=false;self.status="Draft ready. Check language, negations and locations.".into()}
Err(e)=>self.status=e.to_string()
}}
}
let n=&mut self.note;
ui.label("Conversation   /   add speaker labels and correct the draft");
let mut changed=ui.add(TextEdit::multiline(&mut n.turns).desired_rows(3)).changed();
changed|=input(ui,"Reported symptoms or needs *",&mut n.concern);
changed|=input(ui,"Safe meeting point",&mut n.location);
changed|=input(ui,"Requested next action",&mut n.action);
if changed{n.reviewed=false}
ui.checkbox(&mut n.reviewed,"I verified the details and have consent to store them.");
if self.job.is_none()&&button(ui,"Save locally"){
match v.save(n.clone()){
Ok(id)=>{self.status=format!("Saved  /  {}",&id[..10]);*n=Note::default();self.consent=false;self.audio.clear();self.lang.clear()}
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
ui.group(|ui|{ui.colored_label(TEAL,format!("{}   /   Unix time {}",&e.id[..10],e.time));ui.label(details);});
}
}
}}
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
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "DISARGENCY",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([850., 800.]),
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            cc.egui_ctx.set_zoom_factor(1.12);
            Ok(Box::new(Field::default()))
        }),
    )
}
