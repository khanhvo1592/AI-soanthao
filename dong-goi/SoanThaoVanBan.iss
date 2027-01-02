; Bộ cài "Soạn thảo văn bản" — cài cho người dùng hiện tại, không cần quyền quản trị.
#ifndef AppVer
  #define AppVer "1.0.0"
#endif

[Setup]
AppId={{6B1E7C2A-4F3D-4C1B-9E2A-5A0B7C3D9E11}
AppName=Soạn thảo văn bản
AppVersion={#AppVer}
AppVerName=Soạn thảo văn bản {#AppVer}
AppPublisher=Soạn thảo văn bản NĐ 30
DefaultDirName={autopf}\SoanThaoVanBan
DefaultGroupName=Soạn thảo văn bản
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=Output
OutputBaseFilename=SoanThaoVanBan-Setup-{#AppVer}
SetupIconFile=app.ico
UninstallDisplayIcon={app}\SoanThaoVanBan.exe
UninstallDisplayName=Soạn thảo văn bản
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes

[Languages]
Name: "vi"; MessagesFile: "compiler:Default.isl"

[Messages]
vi.WelcomeLabel1=Cài đặt [name]
vi.WelcomeLabel2=Trình cài đặt sẽ cài [name/ver] lên máy tính.%n%nỨng dụng soạn văn bản hành chính đúng thể thức Nghị định 30/2020/NĐ-CP, giao diện giống Word, xuất file .docx.%n%nBấm Next để tiếp tục.
vi.FinishedHeadingLabel=Đã cài xong [name]
vi.FinishedLabel=[name] đã được cài trên máy. Mở ứng dụng từ biểu tượng trên màn hình hoặc menu Start.%n%nLần đầu sử dụng: vào Tệp > Cài đặt cơ quan để nhập tên cơ quan của bạn.
vi.ClickFinish=Bấm Finish để kết thúc.

[CustomMessages]
vi.TaoBieuTuong=Tạo biểu tượng trên màn hình
vi.MoUngDung=Mở Soạn thảo văn bản

[Tasks]
Name: "desktopicon"; Description: "{cm:TaoBieuTuong}"; GroupDescription: "Biểu tượng:"

; Nâng cấp từ bản Python 1.x: dọn thư viện cũ, chỉ khi đúng là thư mục của PyInstaller.
[InstallDelete]
Type: filesandordirs; Name: "{app}\_internal"; Check: LaBanPythonCu

[Files]
Source: "dist\SoanThaoVanBan\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Soạn thảo văn bản"; Filename: "{app}\SoanThaoVanBan.exe"
Name: "{group}\Gỡ cài đặt Soạn thảo văn bản"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Soạn thảo văn bản"; Filename: "{app}\SoanThaoVanBan.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\SoanThaoVanBan.exe"; Description: "{cm:MoUngDung}"; Flags: nowait postinstall skipifsilent

; Dữ liệu người dùng (Documents\SoanThaoVanBan) được giữ lại khi gỡ cài đặt.

[Code]
function LaBanPythonCu: Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\_internal\base_library.zip'));
end;
