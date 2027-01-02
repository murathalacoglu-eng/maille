// A portable, offline reader for a Maille year folder. Windows 10 and later.
// Plain text only. It never starts a mail client, opens links or extracts files.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;
[assembly: DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
[assembly: System.Reflection.AssemblyTitle("Maille Arşiv")]
[assembly: System.Reflection.AssemblyVersion("0.6.0.0")]

internal sealed class Archive : IDisposable {
    const string Lib = "winsqlite3.dll";
    IntPtr db;
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern int sqlite3_open_v2(byte[] path, out IntPtr db, int flags, IntPtr vfs);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern int sqlite3_close(IntPtr db);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern int sqlite3_prepare16_v2(IntPtr db, [MarshalAs(UnmanagedType.LPWStr)] string sql, int bytes, out IntPtr stmt, IntPtr tail);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern int sqlite3_bind_text16(IntPtr stmt, int idx, [MarshalAs(UnmanagedType.LPWStr)] string s, int bytes, IntPtr copy);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern IntPtr sqlite3_column_text16(IntPtr stmt, int column);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern int sqlite3_step(IntPtr stmt);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern int sqlite3_finalize(IntPtr stmt);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern void sqlite3_interrupt(IntPtr db);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)]
    static extern int sqlite3_limit(IntPtr db,int id,int value);

    public Archive(string file) {
        if (!File.Exists(file) || !String.Equals(Path.GetFileName(file),"messages.db",StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException();
        try {
            var path=System.Text.Encoding.UTF8.GetBytes(Path.GetFullPath(file)+"\0");
            if(sqlite3_open_v2(path,out db,1,IntPtr.Zero)!=0) throw new InvalidDataException();
            sqlite3_limit(db,0,134217728);
            Query("PRAGMA trusted_schema=OFF",0,null);
            Query("PRAGMA query_only=ON",0,null);
            if(Query("SELECT year FROM metadata WHERE year BETWEEN 1000 AND 9999 LIMIT 2",1,null).Count!=1)
                throw new InvalidDataException();
        } catch { Dispose(); throw; }
    }
    public void Dispose() { if(db!=IntPtr.Zero) sqlite3_close(db); db=IntPtr.Zero; }
    public List<string[]> Query(string sql,int columns,string value) {
        IntPtr q;
        if(sqlite3_prepare16_v2(db,sql,-1,out q,IntPtr.Zero)!=0)throw new InvalidDataException();
        try {
            var rows=new List<string[]>();
            if(value!=null && sqlite3_bind_text16(q,1,value,-1,new IntPtr(-1))!=0)throw new InvalidDataException();
            int rc;
            while((rc=sqlite3_step(q))==100) {
                var entry=new string[columns];
                for(int col=0;col<columns;col++)entry[col]=Marshal.PtrToStringUni(sqlite3_column_text16(q,col))??"";
                rows.Add(entry);
            }
            if(rc!=101)throw new InvalidDataException();
            return rows;
        } finally { sqlite3_finalize(q); }
    }
    public const int Page=100;
    public List<string[]> Search(string term,int offset,CancellationToken ct) {
        ct.ThrowIfCancellationRequested();
        using(ct.Register(()=>sqlite3_interrupt(db))) {
            var where=term.Length==0?"":" WHERE subject LIKE ?1 ESCAPE '~' OR sender LIKE ?1 ESCAPE '~' OR recipients LIKE ?1 ESCAPE '~' OR files LIKE ?1 ESCAPE '~' OR body LIKE ?1 ESCAPE '~' OR extra LIKE ?1 ESCAPE '~'";
            return Query("SELECT key,datetime(stamp/1000,'unixepoch','localtime'),substr(sender,1,200),substr(subject,1,512),length(files)>0 FROM messages"+where+" ORDER BY stamp DESC,key LIMIT 101 OFFSET "+Math.Max(0,offset),5,
                term.Length==0?null:"%"+term.Replace("~","~~").Replace("%","~%").Replace("_","~_")+"%");
        }
    }
    public string Read(string key) {
        var r=Query("SELECT subject,sender,recipients,files,body FROM messages WHERE key=?1 LIMIT 1",5,key)[0];
        return r[0]+"\r\n\r\nKimden   "+r[1]+"\r\nKime        "+r[2]+
            (r[3].Length>0?"\r\nEkler        "+r[3].Replace("\n",", "):"")+
            "\r\n\r\n"+r[4].Replace("\r\n","\n").Replace("\n","\r\n");
    }
}

internal sealed class Reader : Form {
    readonly ListView list=new ListView {Dock=DockStyle.Fill, View=View.Details, MultiSelect=false,FullRowSelect=true,HideSelection=false,BorderStyle=BorderStyle.None};
    readonly TextBox text=new TextBox {Dock=DockStyle.Fill,Multiline=true,ReadOnly=true,ScrollBars=ScrollBars.Vertical,BackColor=Color.White,BorderStyle=BorderStyle.None};
    readonly TextBox search=new TextBox {Width=284,MaxLength=200,AccessibleName="Arşivde ara"};
    readonly Label status=new Label {Dock=DockStyle.Fill,TextAlign=ContentAlignment.MiddleLeft,AutoEllipsis=true};
    readonly Button prev=ActionButton("Önceki"),next=ActionButton("Sonraki");
    string file,term="";
    int offset;
    CancellationTokenSource pending;
    static Button ActionButton(string name) {
        var b=new Button{Text=name,AutoSize=true,Height=30,FlatStyle=FlatStyle.Flat,BackColor=Color.White,ForeColor=Color.FromArgb(19,66,124),Cursor=Cursors.Hand};
        b.FlatAppearance.BorderColor=Color.FromArgb(167,187,216);
        return b;
    }
    public Reader() {
        Text="Maille Arşiv"; Size=new Size(1100,750); MinimumSize=new Size(790,520); StartPosition=FormStartPosition.CenterScreen;
        Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Font=new Font("Segoe UI",10);BackColor=Color.White;
        var panel=new TableLayoutPanel {Dock=DockStyle.Fill,ColumnCount=1,RowCount=3,Padding=new Padding(12)};
        panel.RowStyles.Add(new RowStyle(SizeType.Absolute,58));
        panel.RowStyles.Add(new RowStyle(SizeType.Percent,100));
        panel.RowStyles.Add(new RowStyle(SizeType.Absolute,36));
        var tools=new FlowLayoutPanel {Dock=DockStyle.Fill,WrapContents=false,Padding=new Padding(7,6,0,0),BackColor=Color.FromArgb(218,226,249)};
        var open=ActionButton("Arşiv aç"); var go=ActionButton("Ara");
        open.Click+=(s,e)=>Choose();
        go.Click+=(s,e)=>LoadPage(0,search.Text.Trim());
        prev.Click+=(s,e)=>LoadPage(offset-Archive.Page,term);
        next.Click+=(s,e)=>LoadPage(offset+Archive.Page,term);
        next.Enabled=prev.Enabled=false;
        search.Margin=new Padding(12,6,0,0);
        tools.Controls.AddRange(new Control[]{open,search,go,prev,next});
        AcceptButton=go;
        var split=new SplitContainer {Dock=DockStyle.Fill,Orientation=Orientation.Horizontal,Height=620,SplitterDistance=296,BackColor=Color.FromArgb(220,228,240)};
        list.Columns.Add("Tarih",159);list.Columns.Add("Gönderen",265);list.Columns.Add("Konu",505);list.Columns.Add("Ek",42);
        split.Panel1.Controls.Add(list);
        split.Panel2.Padding=new Padding(12);split.Panel2.BackColor=Color.White;split.Panel2.Controls.Add(text);
        panel.Controls.Add(tools,0,0);panel.Controls.Add(split,0,1);panel.Controls.Add(status,0,2);Controls.Add(panel);
        status.Text="Bir yılın messages.db dosyasını açın. İletiler salt okunur, düz metin olarak gösterilir.";
        list.SelectedIndexChanged+=(s,e)=>ReadSelection();
        FormClosed+=(s,e)=>{if(pending!=null)pending.Cancel();};
    }
    public void Open(string input) {
        file=Directory.Exists(input)?Path.Combine(input,"messages.db"):input;
        search.Clear();LoadPage(0,"");
    }
    void Choose(){
        using(var d=new OpenFileDialog{Title="Yıl klasöründeki messages.db dosyasını seçin", Filter="Maille arşivi|messages.db",FileName="messages.db",RestoreDirectory=true})
            if(d.ShowDialog()==DialogResult.OK)Open(d.FileName);
    }
    async void ReadSelection(){
        text.Clear();
        if(list.SelectedItems.Count==0)return;
        var item=list.SelectedItems[0];var key=(string)item.Tag;var path=file;
        try{
            var body=await Task.Run(()=>{using(var a=new Archive(path))return a.Read(key);});
            if(!IsDisposed && item.Selected && file==path) {text.Text=body;text.Select(0,0);text.ScrollToCaret();}
        }catch{if(!IsDisposed && item.Selected)text.Text="İleti okunamadı. Yedeği kontrol edin.";}
    }
    async void LoadPage(int at,string query){
        if(file==null){Choose();return;}
        if(pending!=null)pending.Cancel();
        var source=pending=new CancellationTokenSource();
        var path=file;offset=Math.Max(0,at);term=query;
        prev.Enabled=next.Enabled=false;list.Items.Clear();text.Clear();status.Text="Aranıyor…";
        try {
            var rows=await Task.Run(()=>{using(var a=new Archive(path))return a.Search(query,at,source.Token);});
            if(source.IsCancellationRequested||IsDisposed)return;
            list.BeginUpdate();
            try {
                for(int i=0;i<Math.Min(Archive.Page,rows.Count);i++) {
                    var r=rows[i];
                    list.Items.Add(new ListViewItem(new[]{r[1],r[2],r[3],r[4]=="1"?"Var":""}){Tag=r[0]});
                }
            } finally {list.EndUpdate();}
            next.Enabled=rows.Count>Archive.Page;prev.Enabled=offset>0;
            var title=Path.GetFileName(Path.GetDirectoryName(path));
            Text="Maille Arşiv  ·  "+title;
            status.Text=(rows.Count>0?String.Format("{0} – {1}",offset+1,offset+list.Items.Count):"İleti bulunamadı")+"     |     Salt okunur     ·     Ekler yalnızca adlarıyla gösterilir";
            if(list.Items.Count>0)list.Items[0].Selected=true;
        }catch{if(!source.IsCancellationRequested&&!IsDisposed)status.Text="Arşiv okunamadı. Yıl klasöründe geçerli bir messages.db seçin.";}
        finally {if(pending==source)pending=null;source.Dispose();}
    }
    [STAThread] static int Main(string[] args){
        if(args.Length==2&&args[0]=="--test") {
            try {
                using(var a=new Archive(args[1])) {
                    var page=a.Search("",0,CancellationToken.None);
                    if(page.Count!=101||a.Search("%_",0,CancellationToken.None).Count!=1)return 2;
                    if(!a.Read(page[0][0]).Contains("Deneme"))return 3;
                    if(a.Search("x' OR 1=1 --",0,CancellationToken.None).Count!=0)return 4;
                }
                return 0;
            } catch{return 1;}
        }
        Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
        var form=new Reader();if(args.Length>0)form.Shown+=(s,e)=>form.Open(args[0]);
        Application.Run(form);return 0;
    }
}
