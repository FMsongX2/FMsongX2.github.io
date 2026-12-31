+++
title = "Architecting on GCP 정리"
date = 2026-12-31T17:33:49+09:00
description = "Architecting on AWS 구성을 바탕으로 GCP 글로벌 인프라·IAM·네트워킹·컴퓨팅·스토리지·DB·데이터·AI 핵심 서비스와 AWS 차이를 정리한 노트."

[taxonomies]
tags = ["gcp", "architecture"]
categories = ["Cloud"]
+++

> 본 자료는 Google Cloud 학습 및 Customer Engineer 준비의 이해를 돕기 위해서 자체 제작한 압축 정리본이며, Google Cloud의 공식 문서가 아닙니다.
> Architecting on AWS 정리본의 구성과 컨벤션을 맞추고, GCP 고유 핵심 아키텍처와 데이터·AI 서비스를 추가하여 정리했습니다.

## 향후 Google Cloud 솔루션 및 모범 사례 학습을 위한 추가 자료

- Google Cloud Glossary : <https://cloud.google.com/terms/cloud-glossary>
- Google Cloud Training & Skills Boost 추천 경로 - <https://cloud.google.com/learn/training>
  - Google Cloud Online Learning : [Cloud Architecture Center 및 학습 센터](https://cloud.google.com/learn)
  - Skills Boost를 통해 이론 강의, 실습 랩(Qwiklabs), 아키텍처 도전과제 및 자격증(ACE · PCA) 대비 컨텐츠를 온라인으로 학습 가능

![Google Cloud 학습 경로](fig-01.svg)

## Module 1. 아키텍팅 기본 사항

- 고객이 Google Cloud(GCP)로 이전하는 이유 - 종량제, 빠른 리소스 생성, 완전관리형 서비스, 공동 책임 모델, 데이터·AI 차별화
  - 민첩성 증가
    - 출시 시간 단축 및 글로벌 단일 백본 기반 빠른 확장
    - 데이터·AI(BigQuery · Vertex AI)와 인프라의 매끄러운 통합
    - 서버리스(Cloud Run) 및 자동 확장(GKE Autopilot)으로 원활한 크기 조정
  - 복잡성 및 위험 감소
    - 비용 최적화(SUD · CUD · Flexible CUD · Spot VM)
    - 제로 트러스트 보안(BeyondCorp · 기본 저장/전송 암호화)
    - 패치·복제·모니터링 등 복잡한 운영 작업 감소
- GCP 글로벌 인프라
  - Google 데이터 센터 및 사설 광섬유 백본(Private Fiber Network)으로 전 세계 리전을 직접 연결
  - 존(Zone) - 단일 리전 내 전력·냉각·네트워크가 분리된 독립 장애 도메인 (보통 리전당 3개 이상)
  - 리전(Region) - 거버넌스(데이터 상주), 지연 시간, 서비스 가용성, 탄소 배출(CFE), 비용을 기준으로 선택
  - 멀티리전 / 듀얼리전 - Cloud Storage, BigQuery, Cloud Spanner 등이 자동 복제 및 지역 장애 대응 제공
  - Edge PoP / CDN - 사용자 인접 지점에서 Anycast 진입, 캐싱 및 Cloud Armor DDoS 완화 수행
  - **[AWS 차이]** 네트워크 서비스 티어 선택 가능 - Premium Tier(Google 사설 백본 경유, 기본값) vs Standard Tier(공용 인터넷 경유, Egress 비용 절감)

![GCP 글로벌 인프라 및 네트워크 티어](fig-02.svg)

- Google Cloud Architecture Framework (Well-Architected Framework)
  - 클라우드 설계 및 운영의 모범 사례를 6대 핵심 기둥(Pillar)과 교차 관점(AI/ML · 금융 등)으로 제시

![Google Cloud Architecture Framework 6대 기둥](fig-03.svg)

- Architecture Framework 기반 시스템 점검 방법
  - [Well-Architected Framework](https://cloud.google.com/architecture/framework) 원칙과 [Active Assist(Recommender)](https://cloud.google.com/recommender/docs/overview)로 보안·비용·신뢰성 개선 사항 점검
  - Customer Engineer(CE) 관점: 고객 요구사항을 6대 기둥과 트레이드오프(비용 vs 지연 vs SLA)로 구조화하여 제안
- 유용한 자료들
  - [Google Cloud Global Locations](https://cloud.google.com/about/locations)
  - [Google Cloud Architecture Framework](https://cloud.google.com/architecture/framework)
  - [Google Cloud Architecture Center](https://cloud.google.com/architecture)

## Module 2. 리소스 계층 및 액세스 관리

- **[AWS 차이]** GCP 리소스 계층 구조 (Organization → Folder → Project → Resource)
  - Organization - Google Workspace / Cloud Identity 도메인 최상위 노드 (AWS Organizations 관리 계정에 대응)
  - Folder - 부서·환경(Prod/Dev/Shared) 단위로 프로젝트를 묶는 중간 계층 (AWS OU 대응, 중첩 가능)
  - Project - 모든 GCP 리소스의 소유 경계이자 API 활성화·결제·할당량(Quota)·기본 IAM 경계 (AWS Account 대응)
    - Project Name(변경 가능), Project ID(전역 고유·불변), Project Number(시스템 고유 숫자)로 식별
  - 하향식 상속 - 상위 노드의 정책(Allow · Deny · Organization Policy)이 하위 폴더·프로젝트·리소스로 자동 상속

![GCP 리소스 계층 구조](fig-04.svg)

- Cloud IAM (Identity and Access Management)
  - 누가(Principal) 어떤 리소스(Resource)에 어떤 권한(Role)을 갖는지 정의하는 통합 인증·인가 서비스
  - 보안 주체(Principal)
    - Google 계정 / Google 그룹 (운영 시 개별 사용자 대신 그룹에 역할 부여 권장)
    - Service Account (SA) - 애플리케이션·VM·GKE가 사용하는 비인간 주체 **[AWS 차이]** 주체이자 동시에 리소스로 동작(다른 주체에게 가장 권한 부여 가능)
    - Cloud Identity / Google Workspace 도메인 - 기업 전체 사용자 및 그룹 통합
    - Workload Identity Federation (WIF) - AWS IAM, GitHub Actions, Azure AD 등의 외부 토큰을 단기 자격 증명으로 교환 (정적 SA JSON 키 발급 금지 권장)
  - 역할(Role)의 3가지 유형
    - Basic Roles (Owner, Editor, Viewer) - 범위가 매우 넓으므로 운영 환경 사용 비권장
    - Predefined Roles - Google이 서비스별로 세분화해 관리 (예: `roles/storage.objectViewer`)
    - Custom Roles - 최소 권한 원칙을 위해 필요한 개별 Permission만 직접 조합

![GCP IAM 바인딩 및 계층형 평가 필터](fig-05.svg)

- 정책 유형 및 역할 비교

| 정책 유형 | 적용 계층 / 대상 | 핵심 역할 | AWS 대응 개념 |
| --- | --- | --- | --- |
| **IAM Allow Policy** | Org / Folder / Project / 리소스 | 주체에게 역할 부여 (상위 허용은 합산 상속) | IAM Identity / Resource Policy |
| **IAM Deny Policy** | Org / Folder / Project | 특정 주체의 권한을 명시적 거부 (Allow보다 항상 우선) | Explicit Deny Statement |
| **Organization Policy** | Org / Folder / Project | 리소스 *구성 자체*를 제한 (예: 외부 IP 금지, 허용 리전 제한) | AWS Organizations SCP |
| **Principal Access Boundary** | Org / 주체 단위 | 특정 주체가 접근 가능한 리소스 경계 상한 설정 | IAM Permissions Boundary |

- IAM Policy Binding 및 IAM Conditions 예제 (JSON)
  - CEL(Common Expression Language) 기반 조건식으로 시간·리소스 이름 접두어·태그에 따른 동적 권한 제어 가능

```json
{
  "bindings": [
    {
      ★ "role": "roles/storage.objectViewer",            ← 부여할 역할 (Permission 묶음)
      ★ "members": [                                     ← 권한 대상 주체 (Principal)
        "group:data-analysts@example.com",
        "serviceAccount:etl-job@my-proj.iam.gserviceaccount.com"
      ],
      "condition": {                                    ← 선택: 조건부 액세스 (CEL)
        "title": "temp-prefix-access",
        "expression": "resource.name.startsWith('projects/_/buckets/prod/objects/public/')"
      }
    }
  ],
  "etag": "BwXabc123="                                   ← 동시 수정 충돌 방지용 버전 값
}
```

*★ : 바인딩 필수 요소 (IAM Deny Policy는 denyRule / deniedPrincipals / deniedPermissions 사용)*

- 유용한 자료들
  - [IAM 개요 및 리소스 계층](https://cloud.google.com/iam/docs/overview)
  - [서비스 계정 보안 모범 사례](https://cloud.google.com/iam/docs/best-practices-service-accounts)
  - [Workload Identity Federation](https://cloud.google.com/iam/docs/workload-identity-federation)
  - [Organization Policy Service](https://cloud.google.com/resource-manager/docs/organization-policy/overview)

## Module 3. 네트워킹 1

- **[AWS 차이]** Google Cloud VPC (Virtual Private Cloud)
  - **VPC는 글로벌(Global) 리소스** - 단일 VPC가 전 세계 여러 리전을 피어링 없이 사설 백본으로 연결
  - **서브넷(Subnet)은 리전(Regional) 리소스** - 한 리전 내 모든 존(Zone a/b/c)에 걸쳐 자동 확장
  - 서브넷 CIDR은 운영 중단 없이 확장 가능 (단, 축소는 불가 · Secondary IP Range로 GKE Pod/Service 대역 분리)
  - 생성 모드 - Default / Auto Mode(실습용, 리전별 고정 대역) vs **Custom Mode(운영 환경 필수)**
- VPC 설계를 위한 구성 요소
  - VPC - 프로젝트 내 전역 사설 IP 네트워크 공간 (RFC 1918 대역 사용)
  - 서브넷 - 리전 단위 IP 대역 분할 공간 (퍼블릭/프라이빗은 별도 서브넷이 아닌 외부 IP 할당 여부 및 방화벽·라우팅으로 구분)
  - 기본 인터넷 경로 - 외부 IP가 있는 VM과 방화벽이 허용될 때 별도 IGW 생성 없이 외부 인터넷 연결 가능
  - Cloud Router + Cloud NAT - 사설 IP만 가진 VM/GKE에 관리형 아웃바운드 NAT 제공 (소프트웨어 정의, 리전 단위 자동 확장)
  - 라우팅 테이블(Routes) - System-generated / Dynamic(BGP) / Custom Static 경로를 VPC 전역 단위로 관리
  - VPC Firewall Rules - **[AWS 차이]** 별도 NACL·SG로 나뉘지 않고 **Stateful 분산 방화벽**으로 통합 (Hierarchical Firewall Policy로 조직/폴더 단위 일괄 적용 가능)

![GCP 글로벌 VPC와 리전 서브넷 아키텍처](fig-06.svg)

- VPC Firewall Rules 예제 (Ingress / Egress)
  - 우선순위(Priority) 숫자가 낮을수록 먼저 평가되며(0~65535), 기본 규칙은 암묵적 Ingress 전체 거부(65535) + Egress 전체 허용(65535)
  - 적용 대상(Target)을 전체 인스턴스, Network Tag 또는 Service Account로 지정 가능 (보안상 Service Account 기반 권장)

| 방향 | 우선순위 | 동작 | 소스 / 대상 범위 | 프로토콜 / 포트 | Target 및 용도 |
| --- | --- | --- | --- | --- | --- |
| Ingress | 1000 | ALLOW | 0.0.0.0/0 | tcp:443 | SA: `web-sa` (외부 HTTPS 허용) |
| Ingress | 1000 | ALLOW | 35.235.240.0/20 (IAP 대역) | tcp:22, 3389 | IAP TCP Forwarding 기반 SSH/RDP |
| Ingress | 1000 | ALLOW | 35.191.0.0/16, 130.211.0.0/22 | tcp:80, 443 | Google LB 상태 확인(Health Check) |
| Ingress | 65535 | DENY | 0.0.0.0/0 | all | 암묵적 기본 거부 (로깅 미지원) |
| Egress | 1000 | ALLOW | 10.10.16.0/20 | tcp:5432 | 앱 계층 → DB 서브넷 접근 허용 (아래 DENY 65534와 결합해야 제한 완성) |
| Egress | 65534 | DENY | 0.0.0.0/0 | all | 기본 Egress 허용(65535) 차단용 명시적 거부 (위 ALLOW 1000과 세트로 적용) |

- Private Google Access (PGA) - 외부 IP가 없는 VM이 Google API/서비스(GCS, BigQuery 등)에 Google 내부 네트워크로 안전하게 접근
- 유용한 자료들
  - [VPC 네트워크 개요](https://cloud.google.com/vpc/docs/overview)
  - [VPC 방화벽 규칙](https://cloud.google.com/firewall/docs/firewalls)
  - [Cloud NAT 개요](https://cloud.google.com/nat/docs/overview)
  - [Private Google Access](https://cloud.google.com/vpc/docs/private-google-access)

## Module 4. 컴퓨팅

- Compute Engine (GCE)
  - Google 인프라에서 가상 머신(VM)을 제공하는 IaaS 컴퓨팅 서비스 (AWS EC2 대응)
  - 라이브 마이그레이션(Live Migration) - 호스트 유지보수 시 실행 중인 VM을 중단 없이 다른 물리 호스트로 이동
  - VM 시작 관련 주요 고려 사항

![Compute Engine VM 시작 고려 사항](fig-07.svg)

- GCP 리소스 라벨(Labels) 및 태그(Tags) 구분
  - **Labels** - 비용 귀속(Billing Export), 검색·필터링용 키-값 메타데이터 (소문자·숫자·하이픈·밑줄만 허용, AWS Tag 대응)
  - **Network Tags** - VPC 방화벽·라우팅 대상 지정용 문자열 (IAM 제어 대상이 아니므로 운영 환경은 Service Account 기반 권장)
  - **IAM Tags** - 조직 수준에서 조건부 IAM 정책 상속에 사용하는 리소스 태그
- 이미지(Image) 및 인스턴스 템플릿
  - 공용 이미지(Debian, Ubuntu, Container-Optimized OS, Rocky Linux 등), 커스텀 이미지, Marketplace 이미지 지원
  - Machine Image - VM의 디스크·메타데이터·네트워크 설정 전체를 단일 백업 이미지로 캡처
  - Instance Template - MIG 자동 확장 및 동일 VM 대량 배포 시 사용하는 불변 구성 청사진
- Compute Engine 머신 유형 명명 규칙

![Compute Engine 머신 유형 명명 규칙](fig-08.svg)

- 머신 패밀리(Machine Family) 선택 기준
  - 범용(General-purpose) - **E2**(비용 효율), **N2 / N2D / N4**(균형), **C4 / C4A / C3**(고성능 웹·앱), **T2D / T2A**(수평 확장)
  - 메모리 최적화(Memory-optimized) - **M2 / M3 / M4** (SAP HANA, 인메모리 DB)
  - 컴퓨팅 최적화(Compute-optimized) - **C2 / C2D / H3** (HPC, 게임 서버, 시뮬레이션)
  - 스토리지 최적화(Storage-optimized) - **Z3** (고밀도 로컬 NVMe, 대규모 분석 캐시)
  - 가속 컴퓨팅(Accelerator-optimized) - **G2**(L4 추론), **A2 / A3 / A4**(대규모 AI 학습·추론 GPU)
  - **[AWS 차이]** Custom Machine Type 지원 - 사전 정의 규격 외에 vCPU·메모리 비율을 워크로드에 맞게 세밀하게 지정 가능
- 테넌시 · 배치 정책 · 시작 스크립트
  - Sole-tenant Nodes - 물리 서버 단독 점유 (BYOL 라이선스·규정 준수 대응)
  - Placement Policy - Compact(초저지연 인접 배치) / Spread(가용성 분산 배치)
  - Startup Script & Metadata Server - VM 부팅 시 초기화 자동화 (AWS User Data 대응)
  - OS Login - SSH 키를 파일 대신 IAM 권한과 연동해 중앙 관리 (감사 추적 용이)
- 블록 스토리지: Persistent Disk · Hyperdisk · Local SSD
  - **Persistent Disk (PD)** - Standard/Balanced/SSD, 존별(Zonal) 또는 2개 존 동기 복제(Regional PD) 지원
  - **Hyperdisk** (최신 표준) - 용량과 성능(IOPS · 처리량)을 독립적으로 동적 조정 가능
    - Balanced(범용), Extreme(고성능 DB), Throughput(처리량), ML(AI 모델 고속 로딩), Storage Pools(다수 디스크 용량 풀링)
  - **Local SSD** - 물리 호스트 직결 NVMe, 초저지연·임시 캐시/스크래치 용도 (휘발성, 스냅샷 미지원)

![Persistent Disk와 Hyperdisk 및 Snapshot 구조](fig-09.svg)

- Compute Engine 구매 및 할인 옵션
  - 안정적 기본 용량은 **Resource-based CUD**(특정 리전·머신 패밀리, 1년 최대 37% / 3년 최대 55%·메모리 최적화 최대 70%)와 **Compute Flexible CUD**(GCE·GKE·Cloud Run 통합 지출 약정, 1년 28% / 3년 46%)로, 변동 용량은 SUD·온디맨드, 내결함성 배치는 Spot VM으로 혼합 구성

![Compute Engine 가격 및 할인 옵션](fig-10.svg)

- 서버리스 컴퓨팅: Cloud Run & Cloud Run functions
  - **Cloud Run** - 임의 컨테이너 이미지를 HTTP/gRPC/WebSocket 서비스, 배치 Jobs, Worker Pools로 배포 (요청 없을 때 0까지 축소, GPU 연결 지원)
  - **Cloud Run functions** (구 Cloud Functions 2nd gen 통합) - 소스 코드만 배포하면 이벤트(GCS·Pub/Sub·Eventarc·HTTP) 기반으로 실행
  - **[AWS 차이]** AWS Lambda(15분·10GB 제한) 대비 Cloud Run은 긴 요청 타임아웃(최대 60분), 높은 동시성 처리(인스턴스당 최대 1,000 요청), 임의 런타임·바이너리 사용에 유리

![Cloud Run 및 Cloud Run functions 구조](fig-11.svg)

- 유용한 자료들
  - [Compute Engine 머신 패밀리 비교](https://cloud.google.com/compute/docs/machine-resource)
  - [Hyperdisk 개요 및 유형](https://cloud.google.com/compute/docs/disks/hyperdisks)
  - [약정 사용 할인(CUD) 가이드](https://cloud.google.com/compute/docs/instances/committed-use-discounts-overview)
  - [Cloud Run 및 Cloud Run functions](https://cloud.google.com/run/docs/overview/what-is-cloud-run)

## Module 5. 스토리지

- 클라우드 스토리지 선택 기준
  - 블록 스토리지 (PD / Hyperdisk / Local SSD) - VM OS, DB 파일, 짧은 지연 시간의 DAS/SAN 형태
  - 파일 스토리지 (Filestore / NetApp Volumes / Parallelstore) - 다중 VM·GKE Pod가 동시 마운트하는 공유 POSIX·SMB/NFS 파일 시스템
  - 객체 스토리지 (Cloud Storage) - 비정형 데이터, 백업, 데이터 레이크, 미디어, 정적 웹, AI 학습 데이터셋 저장
- Cloud Storage (GCS)
  - 버킷(Bucket) 이름은 전 세계에서 고유하며, 위치 유형을 **Region / Dual-Region(Turbo Replication) / Multi-Region** 중 선택 (생성 후 위치 변경 불가)
  - 객체(Object)는 평면 네임스페이스에 키(접두부 포함)와 메타데이터로 저장되며, 강한 일관성(Strong Consistency) 보장

![Cloud Storage URL 구조 및 스토리지 클래스](fig-12.svg)

- Cloud Storage 보안 및 추가 기능
  - 암호화 - 기본 저장 암호화(Google 관리 키), CMEK(Cloud KMS 고객 관리 키), CSEK(고객 제공 키) 지원
  - 액세스 제어 - **Uniform Bucket-Level Access**(IAM 일원화, 권장) vs Fine-grained(ACL), 임시 접근용 **Signed URL**
  - 보호·규정 준수 - Object Versioning(버전 관리), Soft Delete(실수 삭제 복구), Retention Policy / Bucket Lock(WORM 불변 저장)
  - 고성능·연동 - Parallel Composite Uploads, Transfer Appliance, Cloud Storage FUSE(AI 학습용 마운트), Pub/Sub 이벤트 알림
  - **[AWS 차이]** GCS는 **Archive 클래스조차 밀리초 단위 즉시 읽기** 지원 (단, 최소 보관 365일 및 읽기 비용 높음 · S3 Glacier처럼 복원 대기 시간 없음)
- 공유 파일 스토리지: Filestore · Google Cloud NetApp Volumes · Parallelstore
  - **Filestore** - 완전관리형 NFS (Basic / Zonal / Regional 고가용성, GKE 영구 볼륨 및 웹/CMS 적합)
  - **Google Cloud NetApp Volumes** - SMB/NFSv3/v4.1, Active Directory 연동, 스냅샷·리전 복제 지원 (AWS FSx for ONTAP/Windows 대응)
  - **Parallelstore** - 초고대역폭 병렬 파일 시스템 (대규모 AI/ML 학습·HPC용, AWS FSx for Lustre 대응)

![GCP 공유 파일 스토리지 옵션](fig-13.svg)

- GCP 데이터 마이그레이션 도구
  - **Storage Transfer Service** - AWS S3, Azure Blob, HTTP, 온프레미스 데이터를 GCS로 자동·주기 전송
  - **Transfer Appliance** - 대용량 오프라인 데이터 이동용 암호화 스토리지 장비 (AWS Snow Family 대응)
  - **gcloud storage / BigQuery Data Transfer** - 대량 CLI 병렬 전송 및 SaaS/타 클라우드 데이터 자동 적재
- 유용한 자료들
  - [Cloud Storage 스토리지 클래스 비교](https://cloud.google.com/storage/docs/storage-classes)
  - [Cloud Storage Autoclass](https://cloud.google.com/storage/docs/autoclass)
  - [Filestore 및 공유 파일 스토리지](https://cloud.google.com/filestore/docs/overview)
  - [Storage Transfer Service](https://cloud.google.com/storage-transfer-service)

## Module 6. 데이터베이스

- 관계형 데이터베이스 vs 비관계형(NoSQL) 데이터베이스 선택

| 관계형 데이터베이스 (Cloud SQL · AlloyDB · Spanner) | 비관계형 / NoSQL (Firestore · Bigtable · Memorystore) |
| --- | --- |
| 엄격한 스키마 규칙, 정규화, ACID 트랜잭션 및 조인(Join)이 필요한 경우 | 유연한 스키마(문서/키-값/와이드 컬럼) 또는 초대규모 수평 확장이 필요한 경우 |
| ERP, 결제, 예약, 재고 등 정합성이 최우선인 워크로드 | 모바일/웹 실시간 동기화(Firestore), IoT/시계열/추천(Bigtable), 캐싱(Memorystore) |
| 글로벌 규모에서도 관계형+강한 일관성이 필요하면 **Cloud Spanner** 선택 | 수 페타바이트 처리량·한 자릿수 ms 지연시간이 필요하면 **Cloud Bigtable** 선택 |

- 관리형 서비스와 비관리형 서비스의 책임 범위 차이

![비관리형 vs 관리형 데이터베이스 책임 범위](fig-14.svg)

- 관계형 데이터베이스 라인업
  - **Cloud SQL** - MySQL, PostgreSQL, SQL Server 완전관리형 (Regional HA, 자동 백업, Read Replica, PSC/Private IP 지원)
  - **AlloyDB for PostgreSQL** (GCP 차별화) - PostgreSQL 완전 호환, 컴퓨팅-스토리지 분리 아키텍처로 표준 PG 대비 높은 OLTP 처리량 및 실시간 분석(Columnar Engine) · Vector Search(ScaNN) 지원 (AWS Aurora PG 대응)
  - **Cloud Spanner** (GCP 고유) - 글로벌 수평 확장 관계형 DB, **TrueTime** 기반 외부 일관성 보장, 멀티리전 최대 **99.999% SLA**, GoogleSQL/PostgreSQL 인터페이스 및 내장 벡터 검색 제공
- 비관계형(NoSQL) 데이터베이스 라인업
  - **Firestore** - 서버리스 문서형(Document) NoSQL, 오프라인 동기화·실시간 리스너·Firebase 연동, 리전/멀티리전 강한 일관성, Native / Datastore 모드
  - **Cloud Bigtable** - HBase API 호환 와이드 컬럼 NoSQL, 컴퓨팅/Colossus 스토리지 분리로 무중단 노드 증설, <10ms 지연, Row Key 설계(핫스팟 회피)가 핵심

![Cloud Spanner 및 Cloud Bigtable 아키텍처](fig-15.svg)

- 인메모리 캐시: Memorystore (Redis Cluster · Valkey · Memcached)
  - 느리고 비용이 큰 조인 쿼리, 반복 조회되는 정적 프로필, 세션 저장소, 분산 락·리더보드에 DB 앞단 배치 (Cache-Aside / Write-Through 전략)

| 지원 기능 비교 | Memcached | Redis / Redis Cluster | Valkey |
| --- | --- | --- | --- |
| 밀리초 미만 지연시간 (Sub-ms) | Yes | Yes | Yes |
| 멀티스레드 아키텍처 | Yes | 제한적 (I/O 스레드 · 명령은 단일) | Yes (멀티 I/O 확장) |
| 데이터 영속화(Persistence) · 복제(HA) | - | Yes | Yes |
| 복합 자료구조 · Pub/Sub · 트랜잭션 | - | Yes | Yes |
| 지리공간 인덱스 · 벡터 검색 | - | Yes (일부 버전) | Yes (확장) |

- 데이터베이스 마이그레이션 도구
  - **Database Migration Service (DMS)** - 온프레미스/AWS RDS → Cloud SQL · AlloyDB 최소 중단 CDC 마이그레이션 (이기종 Oracle/SQL Server 전환을 위한 Gemini 기반 스키마 변환 내장)
  - **Datastream** - 서버리스 CDC(변경 데이터 캡처) 복제 도구로 운영 DB 변경분을 BigQuery · Cloud Storage로 실시간 동기화
- 유용한 자료들
  - [Google Cloud 데이터베이스 선택 가이드](https://cloud.google.com/products/databases)
  - [Cloud Spanner 개요 및 TrueTime](https://cloud.google.com/spanner/docs/overview)
  - [AlloyDB for PostgreSQL 개요](https://cloud.google.com/alloydb/docs/overview)
  - [Memorystore 문서](https://cloud.google.com/memorystore/docs)

## Module 7. 모니터링 및 크기 조정

- Cloud Observability에서 수집·모니터링할 대상
  - 메트릭(CPU/메모리/디스크/네트워크 및 커스텀 지표), 애플리케이션 로그, 분산 트레이스, 프로파일 데이터
  - Cloud Audit Logs - 계정 내 API 호출·변경 이력(Admin Activity, Data Access, System Event, Policy Denied)
  - VPC Flow Logs - VPC 인터페이스 송수신 IP 패킷 메타데이터 (보안 분석·네트워크 비용 진단)
- 핵심 관측성 및 이벤트 서비스
  - **Cloud Monitoring** - 지표 수집, 대시보드, SLO/에러 버짓 관리, 임계치 경보, Managed Service for Prometheus 지원
  - **Cloud Logging** - 중앙 로그 저장·조회(Logs Explorer), **Log Router Sink**로 BigQuery · Cloud Storage · Pub/Sub 라우팅
  - **Cloud Trace / Profiler / Error Reporting** - 지연 병목 구간 분산 추적 및 상시 CPU/메모리 프로파일링
  - **Eventarc** - 130+ GCP 서비스 및 Audit Log 이벤트를 CloudEvents 표준으로 Cloud Run · Workflows에 라우팅 (AWS EventBridge 대응)

![Cloud Observability 및 Eventarc 흐름](fig-16.svg)

- Cloud Load Balancing (CLB)
  - **[AWS 차이]** 소프트웨어 정의 완전 분산형 로드 밸런서 - 사전 예열(Pre-warming) 불필요, 단일 **Global Anycast IP**로 전 세계 다중 리전에 트래픽 자동 분산
  - 분류 축 3가지: **External vs Internal** / **Global vs Regional** / **Application(L7 HTTP/HTTPS) vs Network(L4 TCP/UDP Proxy·Passthrough)**
  - 백엔드 지원 대상 - VM 인스턴스 그룹(MIG), GKE NEG, Cloud Run(Serverless NEG), Cloud Storage 버킷, 하이브리드 NEG

![Global Anycast Load Balancer와 MIG](fig-17.svg)

- Managed Instance Groups (MIG) 및 Auto Scaling
  - Instance Template 기반으로 동일 VM 집합을 단일 리소스처럼 관리 (Zonal 또는 멀티존 **Regional MIG** 권장)
  - 핵심 기능 - CPU/LB 사용률/Cloud Monitoring 지표/일정 기반 **Autoscaling**, 비정상 VM 자동 교체(**Autohealing**), 무중단 롤링 업데이트, Stateful MIG 지원
  - 기타 자동 확장 서비스 - GKE(HPA · VPA · Cluster Autoscaler · Node Auto-provisioning), Cloud Run(요청 기반 0→N), Spanner/Bigtable(AutoScaler)
- 유용한 자료들
  - [Cloud Observability 문서](https://cloud.google.com/stackdriver/docs)
  - [Cloud Audit Logs 가이드](https://cloud.google.com/logging/docs/audit)
  - [로드 밸런서 선택 가이드](https://cloud.google.com/load-balancing/docs/choosing-load-balancer)
  - [Managed Instance Groups (MIG)](https://cloud.google.com/compute/docs/instance-groups)

## Module 8. 자동화 및 DevOps

- **[AWS 차이]** GCP는 독자 DSL 대신 **Terraform**을 표준 IaC로 채택하며, 완전관리형 **Infrastructure Manager**로 실행·상태(State) 관리를 제공
- Infrastructure as Code (IaC) 파이프라인

![Terraform 및 Infrastructure Manager 자동화 파이프라인](fig-18.svg)

- Terraform 리소스 정의 예제 (HCL)

```hcl
resource "google_storage_bucket" "app_assets" {          ← 생성할 리소스 유형 · 논리 이름
  ★ name                        = "my-corp-assets-prod"  ← 전역 고유 버킷 이름
  ★ location                    = "ASIA-NORTHEAST3"      ← 리전/멀티리전 (생성 후 불변)
  storage_class               = "STANDARD"             ← 기본 스토리지 클래스
  uniform_bucket_level_access = true                   ← IAM 기반 일원화 보안 (권장)
  versioning { enabled = true }                        ← 객체 버전 관리
}
```

*★ : 버킷 생성 필수 속성 (Terraform 상태 파일은 원격 GCS 버킷에 잠금·버전 관리와 함께 보관 권장)*

- 기타 인프라 배포 및 운영 자동화 도구
  - **Cloud Build** - 서버리스 CI 빌드/테스트/이미지 생성 플랫폼 (AWS CodeBuild 대응)
  - **Cloud Deploy** - GKE · Cloud Run 대상 승인·카나리·롤백 지원 관리형 CD 파이프라인
  - **Config Connector** - Kubernetes CRD(YAML)로 GCP 리소스를 선언적으로 생성·관리 (GitOps 기반)
  - **VM Manager (OS Config)** - 대규모 GCE VM의 OS 패치, 인벤토리, 구성 준수 관리 (AWS Systems Manager 대응)
  - **Gemini Cloud Assist / Code Assist** - AI 기반 아키텍처 설계, 코드 작성, 장애 원인 분석 및 보안 진단 도우미 (Amazon Q Developer 대응)
  - **Google Cloud Deployment Manager** - 레거시 YAML/Python IaC 도구 (신규 프로젝트는 Terraform / Infrastructure Manager 권장)
- 유용한 자료들
  - [Infrastructure Manager 개요](https://cloud.google.com/infrastructure-manager/docs/overview)
  - [GCP Terraform 모범 사례](https://cloud.google.com/docs/terraform/best-practices-for-terraform)
  - [Cloud Build · Cloud Deploy 문서](https://cloud.google.com/build/docs)
  - [VM Manager 개요](https://cloud.google.com/compute/docs/vm-manager)

## Module 9. 컨테이너

- 모놀리식 vs 마이크로서비스 & 컨테이너 장점
  - 코드·런타임·종속성을 단일 표준 OCI 이미지로 패키징하여 VM 대비 빠른 기동, 일관된 실행 환경, 높은 이식성 확보
  - GCP는 레지스트리(**Artifact Registry**) → 오케스트레이션/실행(**GKE · Cloud Run**)으로 표준화

![GCP 컨테이너 스택 및 GKE Standard/Autopilot/Cloud Run 비교](fig-19.svg)

- Google Kubernetes Engine (GKE) 핵심 구성
  - **GKE Standard** - 컨트롤 플레인은 Google 관리, 노드 풀(OS·머신 유형·스케일링)은 고객이 직접 제어 (GPU 커스텀·데몬셋 특수 요구 시 적합)
  - **GKE Autopilot** (GCP 권장) - 노드 프로비저닝·업그레이드·보안 하드닝을 Google이 완전 관리, 실제 **Pod 요청 리소스 단위 과금**
  - **Regional Cluster** - 컨트롤 플레인과 노드를 리전 내 3개 존에 분산하여 고가용성(99.95% SLA) 확보
  - 보안 필수 설정 - **Workload Identity Federation for GKE**(Pod에 SA 권한 바인딩, 노드 키 제거), Private Cluster, **Binary Authorization**(서명된 이미지만 배포)
  - **GKE Enterprise** (구 Anthos) - 멀티 클러스터/하이브리드 통합 관리(Fleet), Cloud Service Mesh(Istio 기반 mTLS·트래픽 제어), Config Sync(GitOps), Multi-Cluster Gateway
- 컨테이너 선택 기준 요약
  - 상태 비저장 API · 마이크로서비스 · 배치 · 빠른 출시 → **Cloud Run**
  - Kubernetes 생태계 · 복잡한 오케스트레이션 · 운영 부담 최소화 → **GKE Autopilot**
  - 특수 커널/커스텀 노드 풀 · 대규모 AI 학습(TPU/GPU 직접 튜닝) → **GKE Standard**
- 유용한 자료들
  - [GKE Autopilot vs Standard 비교](https://cloud.google.com/kubernetes-engine/docs/concepts/types-of-clusters)
  - [Artifact Registry 개요](https://cloud.google.com/artifact-registry/docs/overview)
  - [GKE Enterprise 문서](https://cloud.google.com/kubernetes-engine/enterprise/docs)
  - [GKE Workload Identity 가이드](https://cloud.google.com/kubernetes-engine/docs/how-to/workload-identity)

## Module 10. 네트워킹 2 (연결 및 하이브리드)

- **[AWS 차이]** 다중 프로젝트 네트워크 공유 및 프라이빗 서비스 연결
  - **Shared VPC** - 중앙 네트워크 Host Project가 Global VPC·방화벽·전용선을 소유하고, 여러 Service Project가 서브넷만 IAM 권한으로 공유 사용 (대기업 표준 구조)
  - **VPC Network Peering** - 서로 다른 조직/프로젝트의 VPC 간 사설 IP 연결 (**비전이적 Non-transitive**, IP CIDR 중복 불가)
  - **Private Service Connect (PSC)** - VPC 피어링 없이 단일 내부 IP로 Google API · 관리형 DB(Cloud SQL/AlloyDB) · 타사 SaaS에 단방향 프라이빗 연결 (**CIDR 중복 허용**, AWS PrivateLink 대응)
  - **Private Services Access (PSA)** - Cloud SQL/Memorystore 등 Google 관리형 서비스와 VPC Peering 기반 사설 연결 (신규 설계는 PSC 권장 추세)

![Shared VPC 및 Private Service Connect 아키텍처](fig-20.svg)

- 온프레미스 및 멀티클라우드 하이브리드 연결
  - **HA Cloud VPN** - IPsec 기반 암호화 터널, Cloud Router(BGP 동적 라우팅) 결합 시 Active-Active 구성으로 **99.99% SLA** 제공 (터널당 ~3Gbps)
  - **Cloud Interconnect** - 공용 인터넷을 우회하는 고대역폭·저지연 사설 전용선 (AWS Direct Connect 대응)
    - **Dedicated Interconnect** - 코로케이션 시설 직접 물리 연결 (10Gbps / 100Gbps, 최대 400Gbps)
    - **Partner Interconnect** - 통신사/파트너를 통한 연결 (50Mbps ~ 50Gbps)
    - **Cross-Cloud Interconnect** - AWS · Azure · OCI와 GCP를 직접 전용선으로 연결하는 멀티클라우드 옵션
  - **Network Connectivity Center (NCC)** - 여러 VPC(Spoke), VPN, Interconnect, SD-WAN을 단일 허브-스포크 구조로 통합 관리 (AWS Transit Gateway 대응)

![하이브리드 연결 및 Network Connectivity Center](fig-21.svg)

- 유용한 자료들
  - [Shared VPC 개요](https://cloud.google.com/vpc/docs/shared-vpc)
  - [Private Service Connect (PSC)](https://cloud.google.com/vpc/docs/private-service-connect)
  - [하이브리드 연결 제품 선택](https://cloud.google.com/network-connectivity/docs/how-to/choose-product)
  - [Network Connectivity Center (NCC)](https://cloud.google.com/network-connectivity/docs/network-connectivity-center/concepts/overview)

## Module 11. 서버리스 메시징 · 스트리밍 · 오케스트레이션

- API 관리 계층
  - **API Gateway** - OpenAPI 사양 기반 경량 서버리스 프론트엔드 (Cloud Run · Cloud Run functions 앞단 적합)
  - **Apigee** - 엔터프라이즈 풀 라이프사이클 API 관리 플랫폼 (개발자 포털, 수익화, 쿼터, 보안 정책, 멀티/하이브리드 배포)
- 비동기 메시징 및 큐잉
  - **Cloud Pub/Sub** - 전역 확장 완전관리형 메시지 버스 (At-least-once 전달, Ordering Key, Dead-Letter Topic, **BigQuery/GCS 직접 구독**으로 파이프라인 단순화)
    - **[AWS 차이]** AWS의 SQS(큐) · SNS(팬아웃) · Kinesis Data Streams(수집) 역할을 단일 서비스인 Pub/Sub가 통합 커버
  - **Cloud Tasks** - 소비자 엔드포인트·전송 속도(Rate Limit)·재시도·예약 실행을 세밀하게 제어하는 1:1 작업 큐
  - **Cloud Scheduler** - 완전관리형 Cron 작업 스케줄러 (HTTP, Pub/Sub, App Engine 트리거)
- 스트리밍 처리 및 워크플로 오케스트레이션
  - **Dataflow** - Apache Beam 기반 서버리스 스트리밍·배치 통합 처리 엔진 (자동 확장, 윈도잉, 워터마크, Exactly-once 처리, Kinesis Firehose/Analytics+EMR 스트림 대체)
  - **Workflows** - YAML/JSON 상태 머신으로 Cloud Run · HTTP API · BigQuery · Vertex AI 호출과 재시도/분기를 오케스트레이션 (AWS Step Functions 대응)

![GCP 서버리스 API 및 메시징·스트리밍·워크플로](fig-22.svg)

- 유용한 자료들
  - [Cloud Pub/Sub 개요](https://cloud.google.com/pubsub/docs/overview)
  - [Dataflow (Apache Beam) 문서](https://cloud.google.com/dataflow/docs)
  - [Workflows 문서](https://cloud.google.com/workflows/docs)
  - [Apigee 및 API Gateway](https://cloud.google.com/apigee/docs)

## Module 12. 엣지 · 보안 경계 · 하이브리드 서비스

- **Cloud DNS** - 전역 Anycast 기반 100% SLA 관리형 DNS (Public/Private Zone, DNS Peering, DNS Forwarding, DNSSEC 지원 · AWS Route 53 대응)
- **Cloud CDN & Media CDN**
  - Cloud CDN - Global External Application LB와 통합되어 Google Edge PoP에서 정적/동적 콘텐츠 캐싱 (Signed URL/Cookie 지원)
  - Media CDN - 유튜브 전송 인프라 기반 초고대역폭 영상·스트리밍·게임 에셋 전용 CDN
- **Cloud Armor** **[AWS 차이]** AWS Shield(DDoS)와 AWS WAF(웹 방화벽)를 통합 제공
  - Standard(기본 L3/L4 상시 DDoS 방어 무료) + Enterprise(ML 기반 Adaptive Protection, L7 WAF, Bot/reCAPTCHA 관리, Named IP Lists)
- **Identity-Aware Proxy (IAP)** - VPN 없이 사용자 신원과 기기 상태를 검증해 내부 웹 앱·SSH/RDP 접근을 허용하는 BeyondCorp 제로 트러스트 게이트웨이
- **Google Distributed Cloud (GDC)** - 온프레미스·엣지·망분리(Air-gapped) 환경에서 GKE 및 Vertex AI를 구동 (AWS Outposts 대응)

![Cloud Armor 방어 계층 및 Google Distributed Cloud](fig-23.svg)

- 유용한 자료들
  - [Cloud DNS 개요](https://cloud.google.com/dns/docs/overview)
  - [Cloud CDN 및 Media CDN](https://cloud.google.com/cdn/docs)
  - [Cloud Armor 보안 정책](https://cloud.google.com/armor/docs/cloud-armor-overview)
  - [Google Distributed Cloud (GDC)](https://cloud.google.com/distributed-cloud/docs)

## Module 13. 백업 및 복구 (DR)

- **Backup and DR Service**
  - Compute Engine VM, Persistent Disk, Cloud SQL, AlloyDB, GKE, VMware Engine, 온프레미스 DB 등을 중앙 정책으로 자동 백업·모니터링하는 완전관리형 서비스 (AWS Backup 대응)
  - Backup Vault - 변경 불가능(Immutable)하고 삭제가 방지된 암호화 보관소로 랜섬웨어 대응력 확보
  - 네이티브 백업 조합 - GCS 멀티리전/Turbo Replication, PD/Hyperdisk 타 리전 Snapshot, Cloud SQL Cross-Region Replica, BigQuery Time Travel(최대 7일)
- 재해 복구(DR) 전략 비교 - 비용 vs RTO(복구 목표 시간) / RPO(복구 목표 시점)

![GCP DR 전략 스펙트럼](fig-24.svg)

- 유용한 자료들
  - [Backup and DR Service 개요](https://cloud.google.com/backup-disaster-recovery/docs)
  - [GCP 재해 복구 설계 가이드](https://cloud.google.com/architecture/dr-scenarios-planning-guide)

## Module 14. 데이터 분석 및 거버넌스 (GCP 추가 핵심)

- GCP가 엔터프라이즈 시장에서 가장 강력한 차별화를 보이는 모던 데이터·분석 영역 (CE 고객 미팅 단골 주제)
- **BigQuery** - 완전관리형 서버리스 엔터프라이즈 데이터 웨어하우스 / 레이크하우스
  - **컴퓨팅(Dremel) · 스토리지(Colossus) 분리** - 저장 비용과 쿼리 비용을 독립적으로 과금·자동 확장
  - 과금 모델 - On-demand(스캔 바이트당) vs **BigQuery Editions(Slot 예약 · 오토스케일링)**
  - 비용·성능 최적화 핵심 - `SELECT *` 금지, **Partitioning**(날짜/정수 분할) + **Clustering**(정렬 보관), BI Engine(인메모리 가속), Materialized View
  - 확장 기능 - **BigLake**(GCS/S3/Azure 위 Iceberg·Parquet 통합 거버넌스), **BigQuery ML**(SQL로 모델 학습/추론), **BigQuery Omni**(멀티클라우드 제자리 분석), Gemini in BigQuery
- 데이터 처리·거버넌스·BI 생태계
  - **Dataproc** - 관리형 Apache Spark / Hadoop / Trino 클러스터 및 Serverless Spark (AWS EMR 대응)
  - **Dataform** - BigQuery 내부 SQL 기반 ELT 변환·버전 관리·테스트 (dbt와 유사한 네이티브 도구)
  - **Dataplex Universal Catalog** - 분산 데이터 레이크/웨어하우스 통합 메타데이터 카탈로그, 계보(Lineage), 품질 검사, 보안 정책 일원화
  - **Looker** - LookML 시맨틱 레이어로 전사 지표 정의를 통일하는 엔터프라이즈 BI 플랫폼

![BigQuery 중심 GCP 모던 데이터 파이프라인](fig-25.svg)

- 유용한 자료들
  - [BigQuery 아키텍처 개요](https://cloud.google.com/bigquery/docs/introduction)
  - [BigQuery 비용 최적화 모범 사례](https://cloud.google.com/bigquery/docs/best-practices-costs)
  - [Dataplex Universal Catalog](https://cloud.google.com/dataplex/docs/introduction)
  - [Looker 문서](https://cloud.google.com/looker/docs)

## Module 15. AI · 에이전트 · 보안 플랫폼 (GCP 추가 핵심)

- **Vertex AI** - 생성형 AI · 에이전트 · 전통 ML을 통합하는 엔드투엔드 AI 플랫폼
  - **Model Garden** - Gemini(멀티모달), Imagen, Veo 등 1st-party 모델과 Claude, Llama, Gemma 등 200+ 오픈/파트너 모델 원스톱 배포·API 제공
  - **Vertex AI Agent Builder · Agent Engine** - 프로덕션급 AI 에이전트를 위한 관리형 런타임, 장기 기억(**Memory Bank**), 세션 관리, 평가(Eval), 관측성 제공
  - **Grounding & RAG** - Google Search, Vertex AI Search, RAG Engine, Vector Search(ScaNN)로 환각 완화 및 사내 데이터 연동
  - **MLOps** - Vertex AI Pipelines(Kubeflow), Feature Store(온라인 Bigtable/오프라인 BigQuery 연동), Model Registry, 지도 미세조정(SFT/LoRA)
- **AI Hypercomputer (TPU · GPU 가속 인프라)**
  - **Cloud TPU** - Google 자체 설계 AI 가속기(v5e/v5p, Trillium v6e 등), XLA/JAX/PyTorch 기반 대규모 학습 및 비용 효율적 추론에 강점
  - **NVIDIA GPU** - G2(L4), A3(H100), A4(Blackwell) VM 및 GKE 추론/학습 지원 + Hyperdisk ML로 대용량 모델 가중치 고속 로딩
- 통합 보안 · 데이터 보호 스택
  - **Security Command Center (SCC)** - 자산 탐지, 취약점, 잘못된 구성, 공격 경로(Attack Path) 시뮬레이션 통합 CSPM (AWS Security Hub + GuardDuty 대응)
  - **Google SecOps (구 Chronicle)** - 페타바이트급 보안 로그 초고속 검색·위협 헌팅·SOAR 자동 대응 플랫폼
  - **Cloud KMS / Cloud HSM / Secret Manager** - 암호화 키(CMEK) 수명 주기 관리 및 API 키/비밀번호 중앙 보관
  - **Sensitive Data Protection (DLP)** - 개인정보(PII) 자동 탐지·분류·마스킹/토큰화
  - **VPC Service Controls (VPC-SC)** - 프로젝트/서비스 경계를 감싸 데이터 유출(Exfiltration)을 네트워크 레벨에서 원천 차단하는 GCP 고유 보안 경계

![Vertex AI 및 AI Hypercomputer와 보안 통합 스택](fig-26.svg)

- 유용한 자료들
  - [Vertex AI 문서 및 Model Garden](https://cloud.google.com/vertex-ai/docs)
  - [Vertex AI Agent Engine](https://cloud.google.com/vertex-ai/generative-ai/docs/agent-engine/overview)
  - [Cloud TPU 및 AI Hypercomputer](https://cloud.google.com/tpu/docs/intro-to-tpu)
  - [Security Command Center & VPC-SC](https://cloud.google.com/security-command-center/docs)

## 부록. AWS ↔ GCP 핵심 서비스 1:1 매핑 및 설계 차이

- AWS 배경을 가진 아키텍트가 GCP로 전환하거나 Customer Engineer 면접에서 트레이드오프를 설명할 때 즉시 참고하는 요약표

| 영역 | AWS 서비스 | GCP 대응 서비스 | 결정적 아키텍처 차이 / 함정 포인트 |
| --- | --- | --- | --- |
| 계층/관리 | Organizations / OU / Account | Organization / Folder / Project | Project가 API·결제·Quota 경계이며, 정책은 하향식 상속 |
| 인증/인가 | IAM / Role / SCP / Identity Center | Cloud IAM / SA / Org Policy / WIF | SA는 주체이자 리소스; 정적 키 대신 WIF 사용 필수 |
| 네트워크 | VPC (리전) / Subnet (AZ) | **Global VPC** / Regional Subnet | VPC가 전 세계 연결, 서브넷은 리전 내 전체 존 포괄 |
| 방화벽 | NACL (Stateless) + SG (Stateful) | VPC Firewall Rules (Stateful 통합) | Network Tag보다 Service Account 기반 규칙 권장 |
| 공유/연결 | RAM VPC Sharing / PrivateLink | Shared VPC / Private Service Connect | PSC는 피어링 없이 CIDR 중복 환경에서도 사설 연결 |
| 하이브리드 | VPN / Direct Connect / TGW | HA VPN / Interconnect / NCC | HA VPN 99.99% SLA; Cross-Cloud Interconnect 지원 |
| VM/컴퓨팅 | EC2 / EBS / Instance Store | Compute Engine / PD·Hyperdisk / Local SSD | Hyperdisk는 용량과 IOPS/처리량 독립 확장; 라이브 마이그레이션 |
| 요금 할인 | RI / Savings Plans / Spot | SUD / CUD / Flexible CUD / Spot VM | Flexible CUD(1년 28% / 3년 46%)는 GCE·GKE·Cloud Run 전체 사용량 통합 적용; Resource-based는 최대 55%(메모리 70%) |
| 서버리스 | Lambda / App Runner | Cloud Run / Cloud Run functions | 임의 컨테이너·GPU·장시간 요청 지원, 0까지 자동 축소 |
| 객체 저장 | S3 (Glacier 복원 대기) | Cloud Storage (Standard~Archive) | **Archive도 밀리초 즉시 읽기**; Autoclass로 자동 계층화 |
| 파일 저장 | EFS / FSx (ONTAP, Lustre) | Filestore / NetApp Volumes / Parallelstore | AI 학습 고속 로딩은 Parallelstore 또는 GCS FUSE 결합 |
| RDBMS | RDS / Aurora | Cloud SQL / AlloyDB / **Cloud Spanner** | Spanner는 글로벌 수평 확장+외부 일관성+99.999% SLA |
| NoSQL | DynamoDB / DocumentDB | Firestore / Cloud Bigtable | 실시간 앱은 Firestore, PB급 시계열/IoT는 Bigtable |
| 캐시/CDC | ElastiCache / DMS / SCT | Memorystore (Redis/Valkey) / DMS / Datastream | Datastream으로 운영 DB 변경분을 BigQuery에 실시간 적재 |
| 관측성 | CloudWatch / CloudTrail / EventBridge | Cloud Monitoring·Logging / Audit Logs / Eventarc | Log Sink로 BigQuery 전송 후 SQL로 대규모 로그 분석 |
| 부하 분산 | ALB / NLB / GWLB (리전) | Cloud Load Balancing (Global Anycast IP) | 사전 예열 없이 단일 IP로 전 세계 다중 리전 트래픽 분산 |
| IaC/CI·CD | CloudFormation / CDK / CodeBuild | Terraform·Infra Manager / Cloud Build·Deploy | 표준 IaC가 Terraform; Config Connector로 K8s GitOps 연계 |
| 컨테이너 | ECR / EKS / ECS / Fargate | Artifact Registry / GKE (Std·Autopilot) | Autopilot은 노드 관리 불필요 + Pod 요청량 단위 과금 |
| 메시징 | SQS / SNS / Kinesis / Step Functions | Pub/Sub / Cloud Tasks / Dataflow / Workflows | Pub/Sub 단일 서비스가 팬아웃·큐·수집 역할을 폭넓게 통합 |
| 엣지/WAF | Route 53 / CloudFront / Shield / WAF | Cloud DNS / Cloud·Media CDN / Cloud Armor | Cloud Armor가 L3/L4 DDoS와 L7 WAF를 통합 제공 |
| DR/백업 | AWS Backup / Outposts | Backup and DR Service / GDC | GDC Air-gapped는 망분리·주권 클라우드 요구 대응 |
| 데이터/DW | Redshift / EMR / Glue / Athena / QuickSight | **BigQuery** / Dataproc / Dataform / Dataplex / Looker | BigQuery는 완전 서버리스 컴퓨팅/스토리지 분리 + BigLake |
| AI/ML | Bedrock / SageMaker / Trainium | **Vertex AI** / Agent Engine / Cloud TPU | Model Garden + Agent Runtime + TPU/GPU AI Hypercomputer |
| 보안/DLP | Security Hub / GuardDuty / KMS / Macie | SCC / Google SecOps / Cloud KMS / SDP / **VPC-SC** | VPC-SC는 데이터 유출을 막는 GCP 고유 서비스 경계 |

> **Customer Engineer(CE) 아키텍처 제안 체크리스트**
> 1) 고객의 비즈니스 목표·규제(데이터 상주/망분리)·현재 기술 스택(AWS/온프렘)을 먼저 확인하고, 2) **보안 가드레일(Org Policy · Shared VPC · WIF · VPC-SC)**과 **비용 모델(CUD/Flexible CUD · Spot · BigQuery Editions)**을 기본안으로 포함하며, 3) **GKE Autopilot / Cloud Run / BigQuery / Spanner / Vertex AI** 등 운영 부담을 낮추는 GCP 차별화 서비스와 트레이드오프를 명확히 비교 설명한다.
