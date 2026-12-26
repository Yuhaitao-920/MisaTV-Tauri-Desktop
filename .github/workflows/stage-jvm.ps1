# 下载并编排 JVM 蜘蛛运行时资源到 src-tauri/resources/jvm/。
# 上游 yagami-hue/MisaTV 是公开仓库，无需 token；镜像优先 + 直连兜底。
$ErrorActionPreference = 'Stop'

$dest = 'src-tauri/resources/jvm'
$d2j = "$dest/d2j"
$shims = "$dest/shims"
$native = "$dest/native"
$maven = "$dest/maven"
$jre = "$dest/jre"
foreach ($d in @($shims,$native,$d2j,$maven,$jre)) { New-Item -ItemType Directory -Force -Path $d | Out-Null }

$rawBase = 'https://raw.githubusercontent.com/yagami-hue/MisaTV/main/assets/jvm'
$ghRaw = @("https://ghfast.top/$rawBase", "https://gh-proxy.com/$rawBase", $rawBase)

function Fetch([string[]]$urls, [string]$out, [int]$minBytes = 100) {
    if ((Test-Path $out) -and ((Get-Item $out).Length -ge $minBytes)) {
        Write-Host "exists $(Split-Path $out -Leaf)"; return
    }
    foreach ($u in $urls) {
        try {
            Invoke-WebRequest -Uri $u -OutFile $out -TimeoutSec 180 -ErrorAction Stop
            if ((Get-Item $out).Length -ge $minBytes) {
                Write-Host ("ok {0} ({1} B)" -f (Split-Path $out -Leaf), (Get-Item $out).Length)
                return
            }
        } catch { Write-Host "fail $u -> $($_.Exception.Message)" }
    }
    throw "download failed: $out"
}

# ── 1) 10 个 shim jar（上游仓库）───────────────────────────────
# 字节数与 SHA-256 钉住上游 0c69b91d5dfe 的 assets/jvm/*.jar 契约（v3.58）。
# 缓存命中也必须逐字节校验；不匹配立即重下并二次校验，避免代理返回错误页/旧包。
$shimDigests = @{
  'stubs.jar'           = @{ bytes = 317134; sha256 = 'e971bc37fd26f1fa1f95f2a71ff98d5c1e837283f90f99219124beacf6e8370f' }
  'spider-host.jar'     = @{ bytes = 50484;  sha256 = 'cf5de3d0ebb7b3e91e470c9df22197b83273bd6b41331481a7767b50976b8d88' }
  'native-bridge.jar'   = @{ bytes = 82155;  sha256 = '36909d77c639e4d300b2d948bc5cf1814967d94b98007f2b0778a9d4e645a4e3' }
  'shell-shim.jar'      = @{ bytes = 8003;   sha256 = 'b6f1ee105c8469606dee0b6d6afb4f16b55c7dddae46c607e7c6633a699d4da1' }
  'aowu-shim.jar'       = @{ bytes = 7403;   sha256 = '5e5dcb1015fc30cfb3b8b0a38f032a1a647a0dc65bf2a486683d53d84c1bed56' }
  'prefs-shim.jar'      = @{ bytes = 7820;   sha256 = 'e74054022cfcf6b0ca2be24870bf45841b33bb290207bba59e13c8cc77f0d3ca' }
  'okhttp4-compat.jar'  = @{ bytes = 1545;   sha256 = '59dd51a358c40887e498d6f567c8d259ce01a7afff5d352727f85c767e957b9c' }
  'proxy-bridge.jar'    = @{ bytes = 952;    sha256 = '317821ae65517e5cfc0b9953f47eb2f499a5ade5ba55b81b8be519e88dd46cc3' }
  'bigstr-repair.jar'   = @{ bytes = 5587;   sha256 = '499be7b6baebc5bfea61fa45910a79684769df1a78a1de22c81f98de78bd6bfc' }
  'go-proxy-shim.jar'   = @{ bytes = 8174;   sha256 = '4213aaf1209a85396693e801d046a1d37b61ad191c27e3fd5dd42dd267ebed58' }
}
function VerifyShim([string]$out, $expect) {
  if (-not (Test-Path $out)) { return $false }
  if ((Get-Item $out).Length -ne [int]$expect.bytes) { return $false }
  $hash = (Get-FileHash -Algorithm SHA256 -Path $out).Hash.ToLowerInvariant()
  return ($hash -eq $expect.sha256)
}
$shimNames = @($shimDigests.Keys | Sort-Object)
foreach ($n in $shimNames) {
  $urls = $ghRaw | ForEach-Object { "$_/$n" }
  $target = "$shims/$n"
  if (VerifyShim $target $shimDigests[$n]) {
    Write-Host "verified $n ($($shimDigests[$n].bytes) B, SHA256 ok)"
    continue
  }
  if (Test-Path $target) { Remove-Item -LiteralPath $target -Force }
  Fetch $urls $target $shimDigests[$n].bytes
  if (-not (VerifyShim $target $shimDigests[$n])) {
    throw "shim digest mismatch: $n (expected $($shimDigests[$n].sha256))"
  }
  Write-Host "verified $n ($($shimDigests[$n].bytes) B, SHA256 ok)"
}

# ── 2) Maven 宿主库（9）────────────────────────────────────────
$mavens = @(
  'com/squareup/okhttp3/okhttp/3.14.9/okhttp-3.14.9.jar',
  'com/squareup/okio/okio/1.17.5/okio-1.17.5.jar',
  'com/google/code/gson/gson/2.10.1/gson-2.10.1.jar',
  'org/jsoup/jsoup/1.17.2/jsoup-1.17.2.jar',
  'org/json/json/20180813/json-20180813.jar',
  'org/slf4j/slf4j-api/2.0.16/slf4j-api-2.0.16.jar',
  'org/slf4j/slf4j-simple/2.0.16/slf4j-simple-2.0.16.jar',
  'org/bouncycastle/bcprov-jdk18on/1.78.1/bcprov-jdk18on-1.78.1.jar',
  'org/xerial/sqlite-jdbc/3.46.1.0/sqlite-jdbc-3.46.1.0.jar'
)
$mavenBases = @(
  'https://maven.aliyun.com/repository/public/',
  'https://mirrors.cloud.tencent.com/nexus/repository/maven-public/',
  'https://mirrors.huaweicloud.com/repository/maven/',
  'https://repo1.maven.org/maven2/'
)
foreach ($rel in $mavens) {
  $name = Split-Path $rel -Leaf
  $urls = $mavenBases | ForEach-Object { "$_$rel" }
  Fetch $urls "$maven/$name" 100
}

# ── 3) unidbg 0.9.9 运行期（18）───────────────────────────────
$unidbg = @(
  'com/github/zhkl0228/unidbg-android/0.9.9/unidbg-android-0.9.9.jar',
  'com/github/zhkl0228/unidbg-api/0.9.9/unidbg-api-0.9.9.jar',
  'com/github/zhkl0228/unidbg-unicorn2/0.9.9/unidbg-unicorn2-0.9.9.jar',
  'com/github/zhkl0228/unidbg-dynarmic/0.9.9/unidbg-dynarmic-0.9.9.jar',
  'com/github/zhkl0228/unicorn/1.0.15/unicorn-1.0.15.jar',
  'com/github/zhkl0228/capstone/3.1.8/capstone-3.1.8.jar',
  'com/github/zhkl0228/keystone/0.9.7/keystone-0.9.7.jar',
  'com/github/zhkl0228/demumble/1.0.4/demumble-1.0.4.jar',
  'commons-codec/commons-codec/1.21.0/commons-codec-1.21.0.jar',
  'org/apache/commons/commons-collections4/4.5.0/commons-collections4-4.5.0.jar',
  'commons-io/commons-io/2.21.0/commons-io-2.21.0.jar',
  'com/alibaba/fastjson/1.2.83/fastjson-1.2.83.jar',
  'net/dongliu/apk-parser/2.6.10/apk-parser-2.6.10.jar',
  'net/java/dev/jna/jna/5.10.0/jna-5.10.0.jar',
  'org/scijava/native-lib-loader/2.3.5/native-lib-loader-2.3.5.jar',
  'org/slf4j/slf4j-api/2.0.16/slf4j-api-2.0.16.jar',
  'org/slf4j/slf4j-simple/2.0.16/slf4j-simple-2.0.16.jar',
  'org/ow2/asm/asm/9.7/asm-9.7.jar'
)
foreach ($rel in $unidbg) {
  $name = Split-Path $rel -Leaf
  $urls = $mavenBases | ForEach-Object { "$_$rel" }
  Fetch $urls "$native/$name" 100
}

# ── 4) dex2jar 2.4（pxb1988 release zip，含 23 个 jar）────────
# 用 GitHub API asset 下载（api.github.com 在 Actions runner 上必然可达，
# 避免 ghfast.top DNS 失败 / gh-proxy 返回错误页）。asset id 128841692 = dex-tools-v2.4.zip。
$d2jZip = 'dex-tools-v2.4.zip'
$assetApi = 'https://api.github.com/repos/pxb1988/dex2jar/releases/assets/128841692'
$zipOk = $false
try {
  Invoke-WebRequest -Uri $assetApi -OutFile $d2jZip -TimeoutSec 300 -Headers @{
    'Authorization' = "token $env:GITHUB_TOKEN"
    'Accept' = 'application/octet-stream'
    'User-Agent' = 'wb'
  } -ErrorAction Stop
  if ((Get-Item $d2jZip).Length -gt 1MB) { $zipOk = $true; Write-Host "d2j zip via API: $((Get-Item $d2jZip).Length) B" }
} catch { Write-Host "d2j API fail -> $($_.Exception.Message)" }
if (-not $zipOk) {
  # API 失败再退回 release 直连
  foreach ($u in @(
    'https://github.com/pxb1988/dex2jar/releases/download/v2.4/dex-tools-v2.4.zip',
    'https://gh-proxy.com/https://github.com/pxb1988/dex2jar/releases/download/v2.4/dex-tools-v2.4.zip'
  )) {
    try {
      Invoke-WebRequest -Uri $u -OutFile $d2jZip -TimeoutSec 300 -ErrorAction Stop
      if ((Get-Item $d2jZip).Length -gt 1MB) { $zipOk = $true; break }
    } catch { Write-Host "d2j fail $u -> $($_.Exception.Message)" }
  }
}
if (-not $zipOk) { throw 'dex2jar zip download failed' }
$sevenZip = 'C:\Program Files\7-Zip\7z.exe'
if (-not (Test-Path $sevenZip)) { $sevenZip = '7z' }
# 解压全部到临时目录，再递归把所有 jar 汇到 d2j 根（zip 内可能有 lib/ 子目录）。
$d2jStage = 'd2j_extract'
New-Item -ItemType Directory -Force -Path $d2jStage | Out-Null
& $sevenZip x -y -o"$d2jStage" $d2jZip | Out-Null
Get-ChildItem -Path $d2jStage -Recurse -Filter *.jar | ForEach-Object {
  Copy-Item -Path $_.FullName -Destination "$d2j/$($_.Name)" -Force
}
if (-not (Test-Path "$d2j/dex-tools-v2.4.jar")) {
  Write-Host "d2j listing: $((Get-ChildItem $d2jStage -Recurse -File | Select-Object -First 20 -ExpandProperty Name) -join ', ')"
  throw 'dex-tools jar not extracted'
}
Write-Host "d2j jars: $((Get-ChildItem $d2j -Filter *.jar).Count)"

# ── 5) Temurin JRE 17（含 java.exe）────────────────────────────
$jreName = 'OpenJDK17U-jre_x64_windows_hotspot_17.0.13_11.zip'
$jreUrls = @(
  "https://ghfast.top/https://github.com/adoptium/temurin17-binaries/releases/download/jdk-17.0.13%2B11/$jreName",
  "https://gh-proxy.com/https://github.com/adoptium/temurin17-binaries/releases/download/jdk-17.0.13%2B11/$jreName",
  "https://github.com/adoptium/temurin17-binaries/releases/download/jdk-17.0.13%2B11/$jreName"
)
$jreOk = $false
foreach ($u in $jreUrls) {
  try {
    Invoke-WebRequest -Uri $u -OutFile 'jre.zip' -TimeoutSec 400 -ErrorAction Stop
    if ((Get-Item 'jre.zip').Length -gt 30MB) { $jreOk = $true; break }
  } catch { Write-Host "jre fail $u -> $($_.Exception.Message)" }
}
if (-not $jreOk) { throw 'JRE download failed' }
& $sevenZip x -y -o"jre_extract" 'jre.zip' | Out-Null
$javaExe = Get-ChildItem -Path 'jre_extract' -Recurse -Filter 'java.exe' | Select-Object -First 1
if (-not $javaExe) { throw 'java.exe not found in JRE archive' }
$jreRoot = $javaExe.Directory.Parent.FullName
Copy-Item -Path (Join-Path $jreRoot '*') -Destination "$jre" -Recurse -Force
if (-not (Test-Path "$jre/bin/java.exe")) { throw 'java.exe not staged into resources/jvm/jre' }
Write-Host "JRE staged: $jre/bin/java.exe"

Write-Host "=== jvm resources ready ==="
Get-ChildItem -Path 'src-tauri/resources/jvm' -Recurse -File | Group-Object { $_.Directory.Name } | ForEach-Object { "$($_.Name): $($_.Count) files" }
