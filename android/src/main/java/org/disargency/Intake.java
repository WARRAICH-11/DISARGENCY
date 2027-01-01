package org.disargency;

import android.app.Activity;
import android.content.Intent;
import android.graphics.drawable.GradientDrawable;
import android.graphics.BitmapFactory;
import android.net.Uri;
import android.media.*;
import android.os.Bundle;
import android.widget.*;
import android.view.WindowManager;
import com.sun.jna.*;
import java.io.*;
import org.json.*;

public class Intake extends Activity {
    public interface Engine extends Library {
        Pointer field_call(String request);
        void field_free(Pointer result);
    }
    LinearLayout form;
    EditText secret, pass, turns, concern, location, action;
    CheckBox review, consent;
    TextView status, history;
    Button mic, save, list;
    volatile boolean recording;

    Uri transfer;
    EditText url, token;
    CheckBox groups;
    Spinner language;
    String[] codes={"","ur","en","ar","es","it","pt","fr","de"};
    android.os.Handler timer=new android.os.Handler(android.os.Looper.getMainLooper());
    Runnable lock=()->{recording=false;finish();};
    boolean working;
    boolean pickerOpen;
    @Override protected void onStop(){
        super.onStop();
        if(!pickerOpen && !isChangingConfigurations()){
            recording=false;
            pass.setText("");secret.setText("");token.setText("");history.setText("");
            finish();
        }
    }
    void openPicker(Intent intent,int code){
        try{
            pickerOpen=true;
            startActivityForResult(intent,code);
        }catch(android.content.ActivityNotFoundException e){
            pickerOpen=false;
            message("No document picker available on this device");
        }
    }
    @Override public void onUserInteraction(){
        super.onUserInteraction();
        timer.removeCallbacks(lock);
        timer.postDelayed(lock,300000);
    }
    @Override protected void onDestroy(){
        timer.removeCallbacks(lock);recording=false;super.onDestroy();
    }
    String code(){return codes[language.getSelectedItemPosition()];}
    void choose(int request){
        if(request==12&&!consent.isChecked()){message("Confirm audio permission first");return;}
        Intent i=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE);
        openPicker(i,request);
    }
    void message(String text){
        status.setText(text);
        Toast.makeText(this,text,Toast.LENGTH_LONG).show();
    }
    int dp(int n){return (int)(getResources().getDisplayMetrics().density*n);}
    void section(String title){
        TextView t=new TextView(this);
        t.setText(title);
        t.setTextColor(0xff00665e);
        t.setTextSize(15);
        t.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        t.setPadding(0,dp(20),0,dp(6));
        form.addView(t);
    }
    EditText entry(String hint) {
        EditText e = new EditText(this);
        e.setHint(hint);
        e.setTextDirection(android.view.View.TEXT_DIRECTION_FIRST_STRONG);
        e.setSaveEnabled(false);
        e.setImeOptions(android.view.inputmethod.EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        e.setTextColor(0xff112c39);
        e.setHintTextColor(0xff526671);
        e.setMinHeight(dp(52));
        e.setImportantForAutofill(android.view.View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        form.addView(e);
        return e;
    }
    Button button(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextColor(0xffffffff);
        GradientDrawable bg=new GradientDrawable();
        bg.setColor(0xff00665e);
        bg.setCornerRadius(dp(12));
        b.setBackground(bg);
        LinearLayout.LayoutParams layout=new LinearLayout.LayoutParams(-1,dp(50));
        layout.setMargins(0,dp(10),0,0);
        b.setLayoutParams(layout);
        form.addView(b);
        return b;
    }
    public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        ScrollView scroll = new ScrollView(this);
        form = new LinearLayout(this);
        form.setOrientation(LinearLayout.VERTICAL);
        form.setPadding(dp(20),dp(24),dp(20),dp(32));
        scroll.setBackgroundColor(0xfff4f8f8);
        scroll.setOnApplyWindowInsetsListener((v,i)->{
            v.setPadding(0,i.getSystemWindowInsetTop(),0,i.getSystemWindowInsetBottom());
            return i;
        });
        onUserInteraction();
        for(String file:new String[]{"capture.pcm","capture.wav","language.tmp","handoff.bundle"})new File(getFilesDir(),file).delete();
        try(InputStream in=getAssets().open("field.png")){
            ImageView banner=new ImageView(this);
            banner.setAdjustViewBounds(true);
            banner.setImageBitmap(BitmapFactory.decodeStream(in));
            form.addView(banner);
        }catch(IOException ignored){}
        scroll.addView(form);
        setContentView(scroll);
        TextView title = new TextView(this);
        title.setText("DISARGENCY   /   Field notes\nVerify every transcript • No diagnosis or dispatch");
        title.setTextSize(18); title.setPadding(0,dp(12),0,dp(8));
        title.setTextColor(0xff00665e);
        form.addView(title);
        section("01    /    Encrypted notebook");
        pass = entry("Notebook passphrase (12+ characters)");
        pass.setInputType(129);
        section("02    /    Voice capture");
        language=new Spinner(this);
        ArrayAdapter<String> labels=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,
            new String[]{"Auto-detect language","اردو  •  Urdu","English","العربية  •  Arabic","Español","Italiano","Português","Français","Deutsch"});
        labels.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        language.setAdapter(labels);
        language.setMinimumHeight(dp(52));
        form.addView(language);
        TextView hint=new TextView(this);
        hint.setText("Choose one language per clip. Select Urdu for Urdu script. Check names, numbers and negations with the speaker. Save before leaving the app.");
        form.addView(hint);
        groups=new CheckBox(this);
        groups.setText("Estimate voice groups with permission");
        form.addView(groups);
        consent = new CheckBox(this);
        consent.setText("Permission to record or process this audio");
        form.addView(consent);
        mic = button("Record up to 30 seconds");
        mic.setOnClickListener(v -> {
            if(recording){ recording=false; mic.setEnabled(false); return; }
            if(!consent.isChecked()){status.setText("Confirm recording permission");return;}
            if(checkSelfPermission(android.Manifest.permission.RECORD_AUDIO)!=0){
                requestPermissions(new String[]{android.Manifest.permission.RECORD_AUDIO},1);
                return;
            }
            recording=true;
            mic.setText("Stop and transcribe");
            run("speech");
        });
        button("Import a 16 kHz mono WAV").setOnClickListener(v->choose(12));
        turns=entry("Correct transcript and add speaker labels");
        turns.setMinLines(3);
        button("Translate English to Spanish").setOnClickListener(v->run("translate"));
        section("03    /    Encounter");
        concern=entry("Reported symptoms or needs");
        location=entry("Safe meeting point");
        action=entry("Next action");
        review=new CheckBox(this);
        android.text.TextWatcher edits=new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence s,int start,int count,int after){}
            public void onTextChanged(CharSequence s,int start,int before,int count){review.setChecked(false);}
            public void afterTextChanged(android.text.Editable e){}
        };
        for(EditText e:new EditText[]{turns,concern,location,action})e.addTextChangedListener(edits);
        review.setText("Details verified and storage consent obtained");
        form.addView(review);
        save=button("Save locally");
        list=button("Open notebook");
        save.setOnClickListener(v->run("save"));
        list.setOnClickListener(v->run("list"));
        status=new TextView(this);
        history=new TextView(this);
        form.addView(status);
        form.addView(history);
        pass.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence s,int start,int count,int after){}
            public void onTextChanged(CharSequence s,int start,int before,int count){history.setText("");}
            public void afterTextChanged(android.text.Editable e){}
        });
        button("Offline phrasebook").setOnClickListener(v->{
            try(BufferedReader reader=new BufferedReader(new InputStreamReader(getAssets().open("phrases.tsv"),"UTF-8"))){
                StringBuilder lines=new StringBuilder();
                String row;
                while((row=reader.readLine())!=null)lines.append(row.replace("\t","\n")).append("\n\n");
                new android.app.AlertDialog.Builder(this).setTitle("EN • UR • AR • ES • IT • PT • FR • DE")
                    .setMessage(lines.toString()).setPositiveButton("Close",null).show();
            }catch(IOException e){status.setText(e.getMessage());}
        });
        section("04    /    Handoff • All saved records");
        secret=entry("Separate transfer passphrase (12+)");
        secret.setInputType(129);
        button("Export encrypted notebook").setOnClickListener(v->new android.app.AlertDialog.Builder(this)
            .setMessage("Confirm permission to share every saved note. Send the transfer passphrase separately.")
            .setPositiveButton("Choose destination",(d,i)->pick(true)).setNegativeButton("Cancel",null).show());
        button("Import encrypted bundle").setOnClickListener(v->pick(false));
        url=entry("HTTPS team object URL");
        token=entry("Device token");
        token.setInputType(129);
        button("Sync encrypted snapshots").setOnClickListener(v->new android.app.AlertDialog.Builder(this)
            .setMessage("Share ALL notes with "+url.getText()+" and merge the server copy? Verify the endpoint and consent before sharing.")
            .setPositiveButton("Exchange",(d,i)->run("sync")).setNegativeButton("Cancel",null).show());
        section("05    /    Language packs");
        TextView packInfo=new TextView(this);
        packInfo.setText("For compact builds, select Arabic, French or German above and install its pack once. Only an explicit download or sync uses the network.");
        form.addView(packInfo);
        button("Get selected speech pack from GitHub").setOnClickListener(v->run("download"));
        button("Install local speech pack (.tzf.gz)").setOnClickListener(v->choose(14));
        button("Install English → Spanish (.argosmodel)").setOnClickListener(v->choose(13));
        button("Clear and close").setOnClickListener(v->finish());
    }
    void pick(boolean exporting){
        Intent intent=new Intent(exporting?Intent.ACTION_CREATE_DOCUMENT:Intent.ACTION_OPEN_DOCUMENT);
        intent.setType(exporting?"application/octet-stream":"*/*");
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        if(exporting)intent.putExtra(Intent.EXTRA_TITLE,"handoff.bundle");
        openPicker(intent,exporting?10:11);
    }
    protected void onActivityResult(int code,int result,Intent intent){
        super.onActivityResult(code,result,intent);
        pickerOpen=false;
        if(code>=10&&code<=14&&result==RESULT_OK&&intent!=null&&intent.getData()!=null){
            transfer=intent.getData();
            run(new String[]{"export","import","wav","install","pack"}[code-10]);
        }
    }
    void copy(InputStream source,OutputStream destination)throws IOException{copy(source,destination,16777216);}
    void copy(InputStream source,OutputStream destination,int limit)throws IOException{
        try(InputStream in=source;OutputStream out=destination){
            if(in==null||out==null)throw new IOException("Cannot access bundle");
            int count,total=0;
            byte[] buf=new byte[65536];
            while((count=in.read(buf))!=-1){
                total+=count;
                if(total>limit)throw new IOException("File exceeds size limit");
                out.write(buf,0,count);
            }
        }
    }
    protected void onPause(){recording=false;super.onPause();}
    @Override public void onRequestPermissionsResult(int code,String[] permissions,int[] grants){
        super.onRequestPermissionsResult(code,permissions,grants);
        if(code==1){
            message(grants.length>0 && grants[0]==android.content.pm.PackageManager.PERMISSION_GRANTED
                ? "Microphone ready. Tap Record to begin."
                : "Microphone access denied. Type or import a recording.");
        }
    }
    void capture(File file) throws Exception {
        int n=Math.max(8192,AudioRecord.getMinBufferSize(16000,16,2));
        AudioRecord audio=new AudioRecord(MediaRecorder.AudioSource.MIC,16000,16,2,n);
        try(FileOutputStream out=new FileOutputStream(file)){
            if(audio.getState()!=AudioRecord.STATE_INITIALIZED)throw new IOException("16 kHz microphone input unavailable");
            audio.startRecording();
            if(audio.getRecordingState()!=AudioRecord.RECORDSTATE_RECORDING)throw new IOException("Recording could not start");
            byte[] buf=new byte[2048];
            for(int total=0;recording && total<960000;){
                int read=audio.read(buf,0,buf.length);
                if(read<=0)throw new IOException("Recording unavailable");
                out.write(buf,0,read);
                total+=read;
            }
        } finally {audio.release();recording=false;}
        runOnUiThread(()->{mic.setEnabled(false);status.setText("Transcribing…");});
    }
    void models()throws IOException{
        java.util.List<String> available=java.util.Arrays.asList(getAssets().list(""));
        for(String name:new String[]{"silero_vad.onnx","tinylid.bin","en-es-it-pt.tzf","hi-mr-ur.tzf","ar.tzf","fr-de.tzf"}){
            if(!available.contains(name))continue;
            File dest=new File(getFilesDir(),name);
            if(dest.exists())continue;
            File tmp=new File(getFilesDir(),name+".tmp");
            try(InputStream in=getAssets().open(name);FileOutputStream out=new FileOutputStream(tmp)){
                byte[] b=new byte[65536];
                int r;
                while((r=in.read(b))!=-1)out.write(b,0,r);
            }
            if(!tmp.renameTo(dest))throw new IOException("Cannot install models");
        }
    }
    void run(String op){
        if(working)return;
        JSONObject req=new JSONObject();
        try{
            req.put("root",getFilesDir().getPath()).put("op",op.equals("download")?"pack":op)
                .put("language",code()).put("group",groups.isChecked()).put("download",op.equals("download"));
            if(op.equals("sync"))req.put("confirmed",true).put("url",url.getText().toString()).put("token",token.getText().toString());
            if(op.equals("translate"))req.put("text",turns.getText().toString());
            if(op.equals("save")||op.equals("list")||op.equals("export")||op.equals("import")||op.equals("sync"))
                req.put("pass",pass.getText().toString()).put("secret",secret.getText().toString());
            if(op.equals("save"))
            req.put("note",new JSONObject().put("turns",turns.getText().toString())
                .put("concern",concern.getText().toString()).put("location",location.getText().toString())
                .put("action",action.getText().toString()).put("reviewed",review.isChecked()));
        }catch(JSONException e){return;}
        busy(true);
        mic.setEnabled(recording);
        history.setText("");
        status.setText(recording?"Recording…":"Working locally…");
        new Thread(()->{
            File file=new File(getFilesDir(),op.equals("wav")?"capture.wav":"capture.pcm");
            File pack=new File(getFilesDir(),"language.tmp");
            File bundle=new File(getFilesDir(),"handoff.bundle");
            bundle.delete();
            try{
                if(op.equals("speech"))capture(file);
                if(op.equals("wav"))copy(getContentResolver().openInputStream(transfer),new FileOutputStream(file),4194304);
                if(op.equals("speech")||op.equals("wav"))models();
                if(op.equals("install")||op.equals("pack"))copy(getContentResolver().openInputStream(transfer),new FileOutputStream(pack),100000000);
                if(op.equals("import"))copy(getContentResolver().openInputStream(transfer),new FileOutputStream(bundle));
                Engine lib=Native.load("disargency",Engine.class);
                Pointer ptr=lib.field_call(req.toString());
                JSONObject reply;
                try{reply=new JSONObject(ptr.getString(0,"UTF-8"));}finally{lib.field_free(ptr);}
                if(reply.has("error"))throw new IOException(reply.getString("error"));
                if(op.equals("export"))copy(new FileInputStream(bundle),getContentResolver().openOutputStream(transfer,"wt"));
                StringBuilder result=new StringBuilder();
                if(op.equals("list")){
                    JSONArray a=reply.getJSONArray("data");
                    for(int i=0;i<a.length();i++){
                        JSONObject row=a.getJSONObject(i), note=row.getJSONObject("note");
                        result.append("\n").append(row.getString("id").substring(0,10)).append(" • ")
                            .append(note.getString("concern")).append("\n").append(note.getString("location"))
                            .append("\n").append(note.getString("action")).append("\n").append(note.getString("turns")).append("\n");
                    }
                }
                runOnUiThread(()->{
                    if(isDestroyed()||isFinishing())return;
                    if(op.equals("speech")||op.equals("wav"))turns.append("\n"+reply.optString("data"));
                    if(op.equals("translate"))turns.append("\n[ES • verify] "+reply.optString("data"));
                    if(op.equals("save"))for(EditText e:new EditText[]{turns,concern,location,action})e.setText("");
                    history.setText(result);
                    if(op.equals("save"))message("Saved locally");
                    else if(op.equals("list"))message("Notebook opened");
                    else if(op.equals("sync"))message("Server accepted snapshot • "+reply.optInt("data")+" new notes");
                    else if(op.equals("pack")||op.equals("download")||op.equals("install"))message(reply.optString("data"));
                    else if(!op.equals("import")&&!op.equals("export"))message("Verify the draft with the speaker");
                    if(op.equals("export")||op.equals("import")){
                        secret.setText("");
                        status.setText(op.equals("export")?"Bundle exported":reply.optInt("data")+" new notes");
                        Toast.makeText(this,status.getText(),Toast.LENGTH_LONG).show();
                    }
                    if(op.equals("sync")){secret.setText("");token.setText("");}
                    review.setChecked(false);
                    groups.setChecked(false);
                    consent.setChecked(false);
                });
            }catch(Exception e){runOnUiThread(()->{
                if(isDestroyed()||isFinishing())return;
                consent.setChecked(false);
                message(e.getMessage()==null?"Operation unavailable":e.getMessage());
            });}
            finally{recording=false;pack.delete();file.delete();bundle.delete();runOnUiThread(()->busy(false));}
        }).start();
    }
    void busy(boolean value){
        working=value;
        for(int i=0;i<form.getChildCount();i++)form.getChildAt(i).setEnabled(!value);
        if(!value)mic.setText("Record up to 30 seconds");
    }
}
