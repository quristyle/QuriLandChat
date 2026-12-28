# Homebrew Formula — landchatd(릴레이 서버 · 단일 실행 파일)
#
# 클라이언트(cask landchat · formula landchat-portable)와 **별도 패키지**다 —
# 서버는 `landchatd-v*` 태그로 따로 릴리스된다(W-4 분리 배포).
# 버전·체크섬 자리는 릴리스 워크플로가 채운다(render-manifests-landchatd.sh).
class LandChatd < Formula
  desc "Blind relay server for LandChat (rendezvous + hole punch + relay fallback)"
  homepage "https://github.com/SosomLab/landchat"
  version "@VERSION@"

  on_macos do
    on_arm do
      url "https://github.com/SosomLab/landchat/releases/download/landchatd-v@VERSION@/landchatd-@VERSION@-macos-arm64.tar.gz"
      sha256 "@SHA_LANDCHATD_MAC_ARM64@"
    end
    # ⚠️ Intel Mac 자산은 없다(docs/41 §1) — 필요하면 소스 빌드.
  end

  on_linux do
    on_intel do
      url "https://github.com/SosomLab/landchat/releases/download/landchatd-v@VERSION@/landchatd-@VERSION@-linux-x64.tar.gz"
      sha256 "@SHA_LANDCHATD_LINUX_X64@"
    end
    on_arm do
      url "https://github.com/SosomLab/landchat/releases/download/landchatd-v@VERSION@/landchatd-@VERSION@-linux-arm64.tar.gz"
      sha256 "@SHA_LANDCHATD_LINUX_ARM64@"
    end
  end

  def install
    # 최상위 폴더 유무에 기대지 않는다 — 찾아서 확실히 설치(클라 formula와 같은 방침).
    exe = Dir["landchatd", "*/landchatd"].first
    odie "압축물에서 landchatd 실행 파일을 찾지 못했습니다" if exe.nil?
    bin.install exe => "landchatd"
  end

  def caveats
    <<~EOS
      첫 실행이 서버 신원 키(landchatd.key)를 만들고 "서버 신원(핀)"을 출력합니다:
        landchatd --port 47300 --key /usr/local/var/landchatd/landchatd.key --verbose

      방화벽은 TCP·UDP 둘 다 같은 포트(기본 47300)를 열어야 합니다.
      상주(systemd·launchd)·운영 절차: https://github.com/SosomLab/landchat/blob/main/docs/41-landchatd-ops-guide.md
      동작 원리(랑데부·홀펀칭·릴레이): https://github.com/SosomLab/landchat/blob/main/docs/42-relay-rendezvous-walkthrough.md
    EOS
  end

  test do
    # 네트워크를 건드리지 않는 경로만(클라 formula와 같은 규칙).
    assert_match version.to_s, shell_output("#{bin}/landchatd --version")
  end
end
