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
        new File(getFilesDir(),"capture.pcm").delete();
        try(InputStream in=getAssets().open("field.png")){
            ImageView banner=new ImageView(this);
            banner.setAdjustViewBounds(true);
            banner.setImageBitmap(BitmapFactory.decodeStream(in));
            form.addView(banner);
        }catch(IOException ignored){}
        scroll.addView(form);
        setContentView(scroll);
        TextView title = new TextView(this);
        title.setText("DISARGENCY   /   Offline\nEvaluation • Synthetic data only");
        title.setTextSize(18); title.setPadding(0,dp(12),0,dp(8));
        title.setTextColor(0xff00665e);
        form.addView(title);
        section("01    /    Encrypted notebook");
        pass = entry("Notebook passphrase (12+ characters)");
        pass.setInputType(129);
        section("02    /    Voice capture");
        consent = new CheckBox(this);
        consent.setText("Permission to record");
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
        turns=entry("Correct transcript and add speaker labels");
        section("03    /    Encounter");
        concern=entry("Reported symptoms or needs");
        location=entry("Safe meeting point");
        action=entry("Next action");
        review=new CheckBox(this);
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
        button("Offline phrasebook").setOnClickListener(v->{
            try(BufferedReader reader=new BufferedReader(new InputStreamReader(getAssets().open("phrases.tsv"),"UTF-8"))){
                StringBuilder lines=new StringBuilder();
                String row;
                while((row=reader.readLine())!=null)lines.append(row.replace("\t","\n")).append("\n\n");
                new android.app.AlertDialog.Builder(this).setTitle("EN • ES • IT • PT • FR • DE")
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
        button("Clear and close").setOnClickListener(v->finish());
    }
    void pick(boolean exporting){
        Intent intent=new Intent(exporting?Intent.ACTION_CREATE_DOCUMENT:Intent.ACTION_OPEN_DOCUMENT);
        intent.setType(exporting?"application/octet-stream":"*/*");
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        if(exporting)intent.putExtra(Intent.EXTRA_TITLE,"handoff.bundle");
        startActivityForResult(intent,exporting?10:11);
    }
    protected void onActivityResult(int code,int result,Intent intent){
        super.onActivityResult(code,result,intent);
        if((code==10||code==11)&&result==RESULT_OK&&intent!=null&&intent.getData()!=null){
            transfer=intent.getData();
            run(code==10?"export":"import");
        }
    }
    void copy(InputStream source,OutputStream destination)throws IOException{
        try(InputStream in=source;OutputStream out=destination){
            if(in==null||out==null)throw new IOException("Cannot access bundle");
            int count,total=0;
            byte[] buf=new byte[65536];
            while((count=in.read(buf))!=-1){
                total+=count;
                if(total>16777216)throw new IOException("Bundle exceeds 16 MiB");
                out.write(buf,0,count);
            }
        }
    }
    protected void onPause(){recording=false;super.onPause();}
    void capture(File file) throws Exception {
        int n=Math.max(8192,AudioRecord.getMinBufferSize(16000,16,2));
        AudioRecord audio=new AudioRecord(MediaRecorder.AudioSource.MIC,16000,16,2,n);
        try(FileOutputStream out=new FileOutputStream(file)){
            audio.startRecording();
            byte[] buf=new byte[2048];
            for(int total=0;recording && total<960000;){
                int read=audio.read(buf,0,buf.length);
                if(read<=0)throw new IOException("Recording unavailable");
                out.write(buf,0,read);
                total+=read;
            }
        } finally {audio.release();recording=false;}
        runOnUiThread(()->{mic.setEnabled(false);status.setText("Transcribing…");});
        for(String name:new String[]{"silero_vad.onnx","tinylid.bin","en-es-it-pt.tzf","fr-de.tzf"}){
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
        JSONObject req=new JSONObject();
        try{
            req.put("secret",secret.getText().toString()).put("root",getFilesDir().getPath()).put("op",op).put("pass",pass.getText().toString());
            req.put("note",new JSONObject().put("turns",turns.getText().toString())
                .put("concern",concern.getText().toString()).put("location",location.getText().toString())
                .put("action",action.getText().toString()).put("reviewed",review.isChecked()));
        }catch(JSONException e){return;}
        busy(true);
        mic.setEnabled(recording);
        history.setText("");
        status.setText(recording?"Recording…":"Working locally…");
        new Thread(()->{
            File file=new File(getFilesDir(),"capture.pcm");
            File bundle=new File(getFilesDir(),"handoff.bundle");
            bundle.delete();
            try{
                if(op.equals("speech"))capture(file);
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
                    if(op.equals("speech"))turns.append(reply.optString("data"));
                    if(op.equals("save"))for(EditText e:new EditText[]{turns,concern,location,action})e.setText("");
                    history.setText(result);
                    status.setText(op.equals("save")?"Saved locally":op.equals("speech")?"Verify draft":"Notebook opened");
                    if(op.equals("export")||op.equals("import")){
                        secret.setText("");
                        status.setText(op.equals("export")?"Bundle exported":reply.optInt("data")+" new notes");
                        Toast.makeText(this,status.getText(),Toast.LENGTH_LONG).show();
                    }
                    review.setChecked(false);
                    consent.setChecked(false);
                });
            }catch(Exception e){runOnUiThread(()->{status.setText(e.getMessage());Toast.makeText(this,e.getMessage(),Toast.LENGTH_LONG).show();});}
            finally{file.delete();bundle.delete();runOnUiThread(()->busy(false));}
        }).start();
    }
    void busy(boolean value){
        for(int i=0;i<form.getChildCount();i++)form.getChildAt(i).setEnabled(!value);
        if(!value)mic.setText("Record up to 30 seconds");
    }
}
