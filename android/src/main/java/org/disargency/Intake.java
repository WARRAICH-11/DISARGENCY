package org.disargency;

import android.app.Activity;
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
    EditText pass, turns, concern, location, action;
    CheckBox review, consent;
    TextView status, history;
    Button mic, save, list;
    volatile boolean recording;

    EditText entry(String hint) {
        EditText e = new EditText(this);
        e.setHint(hint);
        form.addView(e);
        return e;
    }
    Button button(String text) {
        Button b = new Button(this);
        b.setText(text);
        form.addView(b);
        return b;
    }
    public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        ScrollView scroll = new ScrollView(this);
        form = new LinearLayout(this);
        form.setOrientation(LinearLayout.VERTICAL);
        form.setPadding(40,90,40,70);
        scroll.addView(form);
        setContentView(scroll);
        TextView title = new TextView(this);
        title.setText("DISARGENCY   /   Offline\nPrototype • Synthetic data only");
        title.setTextSize(21);
        title.setTextColor(0xff00665e);
        form.addView(title);
        pass = entry("Notebook passphrase (12+ characters)");
        pass.setInputType(129);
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
        button("Clear and close").setOnClickListener(v->finish());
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
        for(String name:new String[]{"silero_vad.onnx","tinylid.bin","en-es-it-pt.tzf"}){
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
            req.put("root",getFilesDir().getPath()).put("op",op).put("pass",pass.getText().toString());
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
            try{
                if(op.equals("speech"))capture(file);
                Engine lib=Native.load("disargency",Engine.class);
                Pointer ptr=lib.field_call(req.toString());
                JSONObject reply;
                try{reply=new JSONObject(ptr.getString(0,"UTF-8"));}finally{lib.field_free(ptr);}
                if(reply.has("error"))throw new IOException(reply.getString("error"));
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
                    review.setChecked(false);
                    consent.setChecked(false);
                });
            }catch(Exception e){runOnUiThread(()->status.setText(e.getMessage()));}
            finally{file.delete();runOnUiThread(()->busy(false));}
        }).start();
    }
    void busy(boolean value){
        for(int i=0;i<form.getChildCount();i++)form.getChildAt(i).setEnabled(!value);
        if(!value)mic.setText("Record up to 30 seconds");
    }
}
