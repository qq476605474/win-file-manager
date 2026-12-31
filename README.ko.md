# WinFile (Windows 스타일 파일 관리자)

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Español](README.es.md) | [日本語](README.ja.md) | 한국어

macOS, Linux, Windows에서 Windows 파일 탐색기처럼 느껴지고 동작하도록 설계된 파일 관리자입니다. 백엔드는 Rust + Tauri 2를 사용하며 플랫폼 추상화 계층을 갖추고 있습니다. 세 플랫폼용 패키지는 GitHub Actions에서 빌드됩니다.

## 기능

### 창, 탭 및 페인
- 여러 탭, 여러 창, 세션 복원(탭, 경로, 창 위치 및 크기)
- 탭 컨텍스트 메뉴: 복제, 새로 고침, 현재 / 다른 탭 / 왼쪽 / 오른쪽 / 전체 닫기
- "모든 탭" 드롭다운(`Ctrl+Shift+A` / `Cmd+Shift+A`)으로 빠르게 탭 전환
- 듀얼 페인 모드: 페인별 독립 탐색, 크기 조절 가능한 분할선, 페인 간 드래그로 이동
- 새 창, 전체 화면, 창 상태 기억

### 탐색 및 사이드바
- Windows 스타일 브레드크럼 주소 표시줄(형제/하위 폴더 드롭다운 포함)
- `Ctrl+L` / `Alt+D`로 전체 경로 편집, `~`, 상대 경로, 경로 자동 완성 지원
- 뒤로 / 앞으로 / 위로 / 새로 고침(`F5`) 및 방문 기록
- 빠른 액세스: 홈, 데스크톱, 문서, 다운로드, 그림, 동영상, 음악, 응용 프로그램, 공유, 휴지통; 사용자 지정 폴더 고정
- "공유" 가상 보기: macOS 파일 공유(`sharing -l`)로 공유된 폴더 목록
- "위치" 섹션: iCloud Drive, 자동으로 검색되는 OneDrive / Google Drive / Dropbox 폴더, 네트워크 위치(`/Volumes`)
- 지연 로딩 폴더 트리; 용량 막대가 있는 디스크/볼륨 및 추출 지원

### 파일 목록
- 자세히 보기(열 표시/숨기기, 너비 자동 조정/크기 조절, 클릭 정렬)
- 아이콘 보기(작게 / 중간 / 크게 / 매우 크게)
- 이름 / 수정 날짜 / 만든 날짜 / 유형 / 크기별 정렬, 오름차순/내림차순, 자연 정렬, 폴더 우선, 폴더별 설정 기억
- 속성 필터: 이름 정규식, 파일 확장자, 파일 종류, 수정/생성 날짜(오늘, 7일, 30일, 1년, 특정 연도+월, 사용자 지정 범위), 크기 범위
- 즉시 필터 및 재귀 검색(취소 가능, 상위 위치 표시)
- 숨김 파일 표시/숨기기(표시할 때 흐리게 처리), 확장자 표시/숨기기
- `qlmanage`를 통한 이미지 / 동영상 / PDF 썸네일(캐시 지원)
- 대용량 폴더용 가상 스크롤; 상태 표시줄 항목, 선택 개수/크기, 볼륨 정보
- 여러 감시 폴더/페인을 동시에 지원하는 실시간 디렉터리 감시

### 파일 작업
- 새 폴더, 새 텍스트 문서, 인라인 이름 바꾸기, 일괄 이름 바꾸기(접두사/접미사/확장자/번호/템플릿/정규식 바꾸기)
- 복사, 잘라내기, 붙여넣기, 경로 복사, 여러 형식으로 복사, 복사/이동 대상, 보내기, 심볼릭 링크 만들기
- 충돌 처리: 바꾸기 / 건너뛰기 / 둘 다 유지(자동 이름 바꾸기), 모두 적용
- 진행률, 속도, 일시 중지/재개/취소가 있는 백그라운드 전송 큐
- 휴지통으로 이동, 영구 삭제, 복원/완전 삭제/비우기를 지원하는 휴지통 브라우저
- 실행 취소/다시 실행 및 작업 기록 패널(설정에서 기록을 비활성화할 수 있음)
- 중복 파일 찾기(크기 그룹화 + SHA-256 콘텐츠 해시)
- 속성: 크기, 디스크 사용량, 항목 수, Finder 태그 및 댓글, 수정 시간, SHA-256 / SHA-1 / MD5
- 네이티브 `NSPasteboard`를 통한 시스템 클립보드 파일 상호 운용
- 숨김 / 읽기 전용 속성 전환

### 압축 파일
- ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / 분할 볼륨(`.001`)
- 항목 탐색(크기, 압축 크기, 수정 시간, 암호화 배지)
- 전체 / 선택 항목 / 지정한 폴더로 압축 풀기
- 암호화된 압축 파일: ZIP(AES-256) 및 7z / rar 비밀번호 입력과 검증, 잘못된 비밀번호 시 재시도
- 비밀번호, 분할 크기, 사용자 지정 이름을 지원하는 ZIP / 7Z 압축
- ZIP 파일 내 파일 추가/제거(암호화되지 않은 경우만)
- 7z / rar / 분할 지원은 시스템에 `7zz`(7-Zip CLI) 설치 필요

### 미리 보기 및 Quick Look
- 오른쪽 미리 보기 페인: 이미지 확대/회전, 텍스트/코드, Markdown(DOMPurify로 정리), PDF, 오디오/비디오
- `Space`로 시스템 Quick Look 열기

### 도구 및 원격 연결
- 디스크 공간 분석: 폴더나 디스크를 선택해 필요할 때 스캔하고, 하위 폴더를 단계적으로 펼쳐 큰 파일, 빈 폴더, 폴더 사용량을 확인합니다. 삭제 후에는 다시 스캔하지 않고 현재 결과를 갱신합니다
- 정크 파일 정리: 임시 파일, 앱 캐시, 로그, 충돌 보고서를 스캔합니다. 데스크톱, 문서, 다운로드의 정크 파일도 선택적으로 포함할 수 있습니다(기본값 꺼짐). 폴더를 펼쳐 개별 파일/폴더를 선택할 수 있으며 휴지통으로 이동하거나 영구 삭제할 수 있습니다. 정리 후에는 다시 스캔하지 않고 결과를 로컬에서 갱신합니다
- 정리 화이트리스트: 무시할 폴더/파일 경로를 직접 추가할 수 있습니다. `~`(사용자 홈 폴더)와 와일드카드 `*`(한 단계), `**`(여러 단계), `?`(한 문자)를 지원합니다
- 원격 연결: SFTP / FTP / FTPS / SMB / Rsync 및 선택적 SOCKS5/HTTP 프록시를 지원합니다. 저장된 비밀번호는 시스템 키체인에 보관되며 실제로 연결을 사용할 때만 읽습니다. 연결은 열린 원격 탭이 있을 때만 설정되고 관련 탭을 모두 닫으면 해제됩니다

### 모양, 언어 및 단축키
- 밝게 / 어둡게 / 시스템 설정 따르기, 사용자 지정 강조 색
- UI 글꼴 및 글꼴 크기(작게 / 보통 / 크게 / 매우 크게), 밀도(보통 / 컴팩트)
- 도구 모음 스타일: 현대적 명령 모음 / Win10 리본
- 언어: 시스템 설정 따르기(기본값) / 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어, 즉시 적용
- 키맵 프리셋: Windows (Ctrl) / macOS (Cmd)
- 단축키 참조 및 사용자 지정 단축키(충돌 감지, 항목별 / 전체 초기화)
- 얇은 스크롤바

### 시스템 통합
- 시스템 트레이(단색 템플릿 아이콘) 및 창 표시/숨기기용 전역 단축키 `Cmd+Shift+F`
- 네이티브 macOS 메뉴 막대(앱, 파일, 편집, 보기, 창, 도움말), 언어 변경 시 다시 작성되며 시스템 Services 하위 메뉴 포함
- 네이티브 `NSDraggingSession`을 통해 Finder / 다른 앱으로 파일 드래그 아웃; Finder에서 드래그 인 및 창 간 드롭
- 전체 디스크 접근 권한 감지 및 안내; 앱 재시작 도우미
- `tauri-plugin-updater` + `tauri-plugin-process`를 통한 자동 업데이트

## 알려진 제한 사항

- macOS(`.dmg` / `.app`), Linux(`.deb` / `.rpm` / AppImage), Windows(NSIS `.exe` 설치 프로그램) 패키지는 GitHub Actions에서 빌드됩니다.
- 7z, rar, 분할 압축 파일의 보기/추출/생성에는 `7zz`가 필요합니다. RAR은 읽기/추출 전용이며, ZIP 파일 내 직접 편집은 암호화된 압축 파일을 거부합니다.
- 네이티브 드래그 아웃 및 창 간 드롭은 macOS `NSDraggingSession`에 의존합니다. 현재 이 앱의 다른 창으로 드롭하면 복사됩니다.
- 앱 메뉴에는 시스템 Services 하위 메뉴가 포함되어 있지만, 앱 자체는 Finder 컨텍스트 메뉴 서비스 제공자로 등록되지 않았습니다.
- 번역은 런타임에 UI에 적용되며, 일부 백엔드 오류 메시지나 동적으로 구성된 문자열은 중국어로 남아 있을 수 있습니다.
- 휴지통은 앱 자체 저널(`~/Library/Application Support/win-file-manager/trash-journal.json`)을 기반으로 하며 Finder에서 삭제한 항목은 나열하지 않습니다.
- 앱은 샌드박스 처리되지 않으며, 데스크톱, 문서, 다운로드 같은 보호된 폴더에 접근하려면 전체 디스크 접근 권한이 필요할 수 있습니다.
- 앱은 ad-hoc 서명되어 있으며, 재설치 후 macOS가 전체 디스크 접근 권한을 다시 부여하도록 요청할 수 있습니다.

## 자동 업데이트 참고 사항

`tauri-plugin-updater` + `tauri-plugin-process`가 통합되어 있습니다:

- 실행 시 조용히 업데이트 확인; 새 버전이 있으면 안내(나중에 / 버전 무시 / 지금 업데이트)
- WinFile 정보 → 소프트웨어 업데이트에서 수동 확인, 다운로드 진행률, 설치 및 재시작 지원

릴리스 및 업데이트 파이프라인:

- 업데이트 엔드포인트: `https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- 전용 서명 키 쌍이 구성되어 있습니다. 공개 키는 `src-tauri/tauri.conf.json`(`plugins.updater.pubkey`)에 저장되고, 개인 키는 로컬 `internal/win-file-manager.key`에 보관되며(커밋되지 않음) 저장소 시크릿 `TAURI_SIGNING_PRIVATE_KEY`로 저장됩니다.
- `v*` 태그를 푸시하면 GitHub Actions가 `--config src-tauri/tauri.updater.conf.json`으로 빌드하여 업데이터 아티팩트, `.sig` 서명, `latest.json`을 생성한 뒤 Release에 업로드합니다.
- 새 버전을 게시하려면: `package.json` / `src-tauri/tauri.conf.json`의 `version`을 올리고 커밋한 뒤 새 `vX.Y.Z` 태그를 푸시하세요. 설치된 이전 버전은 업데이터 엔드포인트를 통해 업데이트를 발견합니다.

## 기술 스택

- **셸 / 백엔드**: Tauri 2 + Rust(`notify`, `sysinfo`, `walkdir`, `zip` / `tar` / `flate2`)
- **프런트엔드**: Vue 3 + TypeScript + Vite + Pinia
- **UI**: Naive UI + `@vicons/fluent` 아이콘
- **테스트**: Rust 단위 테스트 + Vitest

## 개발 및 빌드

```bash
npm install
npm run desktop:dev        # Tauri + Vite 개발 모드 시작
npm run desktop:build      # macOS .app / .dmg 빌드
npm test                   # 프런트엔드 Vitest
npm run build              # 프런트엔드 타입 검사 + 빌드
cd src-tauri && cargo test # Rust 단위 테스트
```

개발 중 브라우저에서 `http://localhost:1420`을 열면 UI 미리 보기 Mock(`src/services/mockTauri.ts`, 개발 시에만 동적으로 로드되고 프로덕션 빌드에서는 제외)이 활성화됩니다.

## 프로젝트 구조

```
src/                       Vue 3 프런트엔드
  components/              UI 컴포넌트
  stores/                  Pinia 스토어(settings / fs / transfer / ui / pane)
  services/                Tauri invoke 래퍼, 피드백, 개발용 Mock
  utils/                   정렬, 서식, 경로, 글꼴, 단축키, i18n, 일괄 이름 바꾸기
  styles/main.css          테마 변수 및 레이아웃 스타일
src-tauri/src/             Rust 백엔드
  fs_util.rs               디렉터리 목록, 브레드크럼, 유효성 검사, 파일 속성
  platform.rs              플랫폼 추상화(macOS + Windows/Linux 스텁)
  transfer.rs              복사/이동, 충돌 정책, 진행률, 일시 중지/취소
  archive.rs               압축 파일 탐색, 추출, 압축, 암호화, ZIP 편집
  tools.rs                 해시, 중복 파일, 숨김/읽기 전용, Finder 태그/댓글, 시간
  trash.rs                 휴지통 저널 및 복원
  history.rs               실행 취소 / 다시 실행 / 작업 기록
  search.rs                재귀 검색
  disk_usage.rs            디스크 공간 분석
  cleaner.rs               정크 스캔, 정리 규칙 및 화이트리스트
  remote.rs                SFTP / FTP / FTPS / SMB / Rsync 연결 및 전송
  compare.rs               폴더 및 텍스트 비교
  menu.rs                  네이티브 메뉴 막대 및 현지화
  commands.rs              Tauri 명령
  lib.rs / state.rs        앱 설정, 트레이, 전역 단축키, 공유 상태
tests/                     Vitest 단위 테스트
```

## 작성자

- 작성자: qq476605474
- GitHub: <https://github.com/qq476605474>
- Bilibili: <https://space.bilibili.com/29222259>