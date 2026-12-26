# PDD Kit 動手實驗室：Rust 與 Verus

測試全部通過，程式還是可能算錯錢。這個實驗室帶你用運費、結帳與退款三個情境，把需求寫成**可以證明的規格**，再檢查規格本身夠不夠好，最後把證明放進 CI。

- **8 個單元、22 個步驟**，約 105 分鐘。
- **每個步驟都有一個 commit 和一個 tag**，隨時可以切換過去動手做，或直接看結果。
- 不需要形式驗證或數學背景。看得懂函式、`if` 與比較運算就能開始。

> 這是社群製作的繁體中文教材，和 GitHub Next、Microsoft Research 沒有隸屬關係。[PDD Kit](https://github.com/githubnext/pdd-kit) 是研究原型，更新很快。本實驗室以 0.0.18 版實測，日期為 2026-12-26。

## 你會學到

- 用 `requires` 與 `ensures` 寫規格，讀懂驗證器的錯誤訊息。
- 找出太鬆、只寫單向、漏寫狀態的規格。
- 用 SPOT、反向 SPOT 與突變測試檢查規格的品質。
- 說明證明依賴哪些假設，並用測試檢查這些假設。
- 讓 CI 在每次修改之後重新驗證。

## 開始之前

### 需要準備

| 項目 | 說明 |
| --- | --- |
| 作業系統 | macOS、Linux 或 Windows。Linux 需要 glibc 2.38 以上，例如 Ubuntu 24.04 或 Debian 13 |
| [Node.js](https://nodejs.org) | 目前的 LTS 版本。PDD Kit 需要它 |
| Git | 2.23 以上，才有 `git switch` |
| 磁碟空間 | 約 1 GB，用於 Rust 與 Verus |

不需要自己安裝 Rust，PDD Kit 會下載固定版本的 Rust 與 Verus，放在 `~/.pdd-kit/tools`。

**已經用 `rustup` 裝過 Rust 也沒問題。** 這時 PDD Kit 會使用你原有的 `rustup`，第一次執行 `cargo` 時，`rustup` 會依照 `rust-toolchain.toml` 另外下載 Rust 1.100.0，不會改變你的預設版本。

### 安裝

1. 安裝 PDD Kit 0.0.18。`--minimal` 表示只安裝指令，不修改任何 AI 代理人的設定。

   ```sh
   curl -fsSL https://raw.githubusercontent.com/githubnext/pdd-kit/main/scripts/install.sh | bash -s -- --version 0.0.18 --minimal
   ```

   Windows PowerShell：

   ```powershell
   & ([scriptblock]::Create((irm https://raw.githubusercontent.com/githubnext/pdd-kit/main/scripts/install.ps1))) -Version 0.0.18 -Minimal
   ```

2. 開啟新的終端機，安裝 Rust 與 Verus：

   ```sh
   pdd-kit --version
   pdd-kit tool verus install
   ```

第一次安裝要下載工具，需要幾分鐘，請不要等到上課才開始。

## 快速開始

```sh
git clone https://github.com/doggy8088/pdd-kit-lab-rust.git
cd pdd-kit-lab-rust
git switch --detach 01-0-start
eval "$(pdd-kit tool env)"
cargo verus verify
```

看到 `1 verified, 0 errors` 就準備完成了。第一次會先驗證 Verus 的標準函式庫，之後每次檢查通常只要 1 到 2 秒。

`eval "$(pdd-kit tool env)"` 讓目前的終端機找到正確版本的工具，**每次開啟新的終端機都要執行一次**。Windows 的做法請見[疑難排解](#疑難排解)。

## 切換步驟

每個步驟都是一個 commit，也都有一個 tag。**某一步的 tag，就是那一步完成後的樣子。**

| 你想做的事 | 指令 |
| --- | --- |
| 列出全部步驟 | `git tag -n1` |
| 看某一步完成後的結果 | `git switch --detach 01-1-write-spec` |
| 從某一步開始自己做 | `git switch -c my-work 01-0-start` |
| 對照自己的程式與解答 | `git diff 01-1-write-spec -- src` |
| 看這一步改了什麼、為什麼 | `git show 01-1-write-spec` |
| 回到最完整的版本 | `git switch main` |

如果你改過檔案，Git 會拒絕切換。先把修改收起來，再切換一次：

```sh
git stash -u
git switch --detach 01-1-write-spec
```

之後用 `git stash pop` 可以取回修改。確定不要這些修改時，改用 `git switch --discard-changes --detach 01-1-write-spec`。

## 步驟總覽

| Tag | 完成的內容 | 預期結果 |
| --- | --- | --- |
| **01 運費門檻** | | |
| [`01-0-start`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/01-0-start) | 起點，測試全部通過的運費函式 | 2 passed; 0 failed<br>1 verified, 0 errors |
| [`01-1-write-spec`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/01-1-write-spec) | 把運費規則寫成規格 | 0 verified, 1 errors（預期失敗） |
| [`01-2-fix-boundary`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/01-2-fix-boundary) | 修正剛好 500 元的運費 | 1 verified, 0 errors<br>3 passed; 0 failed |
| **02 折價券與結帳** | | |
| [`02-0-start`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/02-0-start) | 起點，折價券讓運費算錯 | 1 verified, 1 errors（預期失敗） |
| [`02-1-fix-checkout`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/02-1-fix-checkout) | 改用折抵後的金額計算運費 | 2 verified, 0 errors |
| **03 迴圈不變量** | | |
| [`03-0-start`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/03-0-start) | 起點，正確的迴圈無法通過驗證 | 1 verified, 1 errors（預期失敗） |
| [`03-1-add-invariant`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/03-1-add-invariant) | 用不變量說明迴圈的進度 | 2 verified, 0 errors |
| **04 退款規格** | | |
| [`04-0-start`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/04-0-start) | 起點，拒絕所有退款也能通過驗證 | 1 verified, 0 errors |
| [`04-1-full-spec`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/04-1-full-spec) | 把退款規格寫成雙向 | 0 verified, 1 errors（預期失敗） |
| [`04-2-implement`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/04-2-implement) | 實作退款邏輯 | 0 verified, 1 errors（預期失敗） |
| [`04-3-fix-overflow`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/04-3-fix-overflow) | 用減法避開溢位 | 1 verified, 0 errors |
| **05 用 SPOT 檢查規格** | | |
| [`05-0-start`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/05-0-start) | 起點，程式正確但規格太鬆 | 1 verified, 0 errors |
| [`05-1-add-spot`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/05-1-add-spot) | 用具體答案檢查規格 | 1 verified, 1 errors（預期失敗） |
| [`05-2-complete-spec`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/05-2-complete-spec) | 補齊規格讓 SPOT 通過 | 2 verified, 0 errors |
| [`05-3-add-refute`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/05-3-add-refute) | 加上一定要失敗的反向 SPOT | 2 verified, 0 errors<br>2 verified, 1 errors（預期失敗） |
| **06 突變測試** | | |
| [`06-0-start`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/06-0-start) | 起點，過鬆的規格放過三個突變 | 3 killed, 3 survived |
| [`06-1-complete-spec`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/06-1-complete-spec) | 補齊規格，抓到全部突變 | 6 killed, 0 survived |
| **07 信任邊界** | | |
| [`07-0-start`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/07-0-start) | 起點，沒有說明理由的假設 | 2 verified, 0 errors<br>1 problem(s)（預期失敗） |
| [`07-1-justify`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/07-1-justify) | 寫下信任的理由 | trust account: justified |
| [`07-2-test-assumption`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/07-2-test-assumption) | 用整合測試檢查假設 | 1 passed; 0 failed<br>trust account: justified |
| **08 放進 CI** | | |
| [`08-1-trust-gate`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/08-1-trust-gate) | 產生 CI 使用的 trust gate | trust account: justified |
| [`08-2-github-actions`](https://github.com/doggy8088/pdd-kit-lab-rust/tree/08-2-github-actions) | 每次修改都重新驗證 | trust gate 檔案是最新版本 |

「預期失敗」的步驟是刻意停在失敗的狀態，讓你練習閱讀錯誤訊息。

## 動手實作

建議依照順序進行。每個單元都從一個 `start` tag 開始，也可以直接跳到有興趣的單元。以下的輸出都來自實際執行，已省略編譯訊息。

### 單元 01：運費門檻（約 10 分鐘）

規則只有一句話：**滿 500 元免運，否則運費 50 元。** 先讀 `src/lib.rs`，花 30 秒判斷這段程式有沒有符合規則，再往下做。

#### `01-0-start`：起點，測試全部通過的運費函式

切換到這一步，再開始這個單元：

```sh
git switch --detach 01-0-start
```

執行：

```sh
cargo test
cargo verus verify
```

預期結果：`2 passed; 0 failed`，接著 `1 verified, 0 errors`

```text
test tests::above_threshold_is_free ... ok
test tests::below_threshold_pays ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

verification results:: 1 verified, 0 errors
```

測試通過，驗證器也顯示 `1 verified, 0 errors`。但這個函式還沒有寫規格，驗證器沒有任何規則可以檢查，所以這個結果不代表程式正確。

#### `01-1-write-spec`：把運費規則寫成規格

從 `01-0-start` 開始動手：

1. 打開 `src/lib.rs`，找到 `shipping_fee`。
2. 在函式簽章與左大括號之間加上 `ensures`，把規則寫成兩條：滿 500 元時 `fee` 是 0，未滿時是 50。
3. 不要改函式內容，先執行驗證，讀懂錯誤指向哪一條規則。

執行：

```sh
cargo verus verify
```

預期結果：`0 verified, 1 errors`（失敗是這一步的正確結果）

```text
error: postcondition not satisfied
  --> src/lib.rs:12:9
   |
12 |         total >= 500 ==> fee == 0,
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^ failed this postcondition
...
16 |     if total > 500 { 0 } else { 50 }
   |     -------------------------------- at the end of the function body
verification results:: 0 verified, 1 errors
```

<details>
<summary>提示</summary>

`==>` 讀作「如果……就……」。第一條可以寫成 `total >= 500 ==> fee == 0,`，記得以逗號結尾。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -8,4 +8,9 @@
 /// 運費規則：滿 500 元免運，否則運費 50 元。
 pub fn shipping_fee(total: u64) -> (fee: u64)
+    ensures
+        // 滿 500 元免運。
+        total >= 500 ==> fee == 0,
+        // 未滿 500 元，運費 50 元。
+        total < 500 ==> fee == 50,
 {
     if total > 500 { 0 } else { 50 }
```

驗證失敗，錯誤指向「滿 500 元免運」這一條。程式寫的是 `total > 500`，所以剛好 500 元時會收 50 元。兩個測試只試了 499 和 501，剛好避開這個金額。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/01-0-start...01-1-write-spec)

</details>

#### `01-2-fix-boundary`：修正剛好 500 元的運費

從 `01-1-write-spec` 開始動手：

1. 修改函式內容，讓它符合兩條規格。
2. 補一個測試，記錄剛好 500 元的案例。
3. 重新執行驗證與測試。

執行：

```sh
cargo verus verify
cargo test
```

預期結果：`1 verified, 0 errors`，接著 `3 passed; 0 failed`

```text
verification results:: 1 verified, 0 errors

test tests::above_threshold_is_free ... ok
test tests::below_threshold_pays ... ok
test tests::exactly_at_threshold_is_free ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

<details>
<summary>提示</summary>

只需要改一個比較運算子。規格不要動，它代表你和使用者的約定。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -14,5 +14,5 @@
         total < 500 ==> fee == 50,
 {
-    if total > 500 { 0 } else { 50 }
+    if total >= 500 { 0 } else { 50 }
 }
 
@@ -32,3 +32,8 @@
         assert_eq!(shipping_fee(501), 0);
     }
+
+    #[test]
+    fn exactly_at_threshold_is_free() {
+        assert_eq!(shipping_fee(500), 0);
+    }
 }
```

把 `>` 改成 `>=` 之後，驗證器確認所有金額都符合兩條規則。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/01-1-write-spec...01-2-fix-boundary)

</details>

**試試看：規格漏掉一個金額，驗證器會提醒你嗎？**

這個實驗會改壞程式。先把自己的修改 commit，或用 `git stash -u` 收起來，再切換到這一步：

```sh
git switch --detach 01-2-fix-boundary
```

把第一條規格的 `total >= 500` 改成 `total > 500`，其他不變，再驗證一次。

```sh
cargo verus verify
```

```text
verification results:: 1 verified, 0 errors
```

仍然通過。規格現在沒有說 500 元該收多少，驗證器也不會提醒你。驗證器只檢查寫下來的規則，漏寫的部分要靠你發現。單元 04 到 06 會練習怎麼找出這種漏洞。

做完後執行 `git restore .`，還原這個實驗的修改。這個指令會清除所有還沒 commit 的變更，執行前先用 `git status` 確認。

### 單元 02：折價券與結帳（約 10 分鐘）

結帳時先扣掉折價券，再看**折抵後的金額**有沒有滿 500 元。`shipping_fee` 已經證明過了，這次的錯誤藏在兩個函式之間。

#### `02-0-start`：起點，折價券讓運費算錯

切換到這一步，再開始這個單元：

```sh
git switch --detach 02-0-start
```

執行：

```sh
cargo verus verify
```

預期結果：`1 verified, 1 errors`（失敗是這一步的正確結果）

```text
error: postcondition not satisfied
  --> src/lib.rs:28:9
   |
28 |         q.payable < 500 ==> q.fee == 50,
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ failed this postcondition
...
32 |     Quote { payable, fee }
   |     ---------------------- at the end of the function body
verification results:: 1 verified, 1 errors
```

`shipping_fee` 通過，`checkout` 失敗。請先讀 `checkout` 的規格，再看它呼叫 `shipping_fee` 時傳了哪個金額。

#### `02-1-fix-checkout`：改用折抵後的金額計算運費

從 `02-0-start` 開始動手：

1. 手算一組會出錯的小計與折價券，例如小計 500 元、折抵 100 元。
2. 修改 `checkout`，讓兩個函式都通過驗證。

執行：

```sh
cargo verus verify
```

預期結果：`2 verified, 0 errors`

```text
verification results:: 2 verified, 0 errors
```

<details>
<summary>提示</summary>

`payable` 是折抵後的金額。看看傳給 `shipping_fee` 的是不是它。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -29,5 +29,5 @@
 {
     let payable = subtotal.saturating_sub(coupon);
-    let fee = shipping_fee(subtotal);
+    let fee = shipping_fee(payable);
     Quote { payable, fee }
 }
```

把 `payable` 傳給 `shipping_fee` 之後，兩個函式都通過。驗證 `checkout` 時，工具只看 `shipping_fee` 的規格，不看它的內容。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/02-0-start...02-1-fix-checkout)

</details>

**試試看：下層的規格少一條，會發生什麼事？**

這個實驗會改壞程式。先把自己的修改 commit，或用 `git stash -u` 收起來，再切換到這一步：

```sh
git switch --detach 02-1-fix-checkout
```

刪掉 `shipping_fee` 的第二條規格 `total < 500 ==> fee == 50,`，再驗證一次。

```sh
cargo verus verify
```

```text
error: postcondition not satisfied
  --> src/lib.rs:27:9
   |
27 |         q.payable < 500 ==> q.fee == 50,
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ failed this postcondition
...
31 |     Quote { payable, fee }
   |     ---------------------- at the end of the function body
verification results:: 1 verified, 1 errors
```

`shipping_fee` 自己通過，失敗的是呼叫它的 `checkout`。下層的規格太弱，上層就沒有足夠的依據完成證明。

做完後執行 `git restore .`，還原這個實驗的修改。這個指令會清除所有還沒 commit 的變更，執行前先用 `git status` 確認。

### 單元 03：迴圈不變量（約 10 分鐘）

檢查購物車裡的每個品項都有庫存。程式是對的，但驗證器不會展開迴圈，需要你告訴它：**每跑一圈，有什麼事情一直成立？**

#### `03-0-start`：起點，正確的迴圈無法通過驗證

切換到這一步，再開始這個單元：

```sh
git switch --detach 03-0-start
```

執行：

```sh
cargo verus verify
```

預期結果：`1 verified, 1 errors`（失敗是這一步的正確結果）

```text
error: postcondition not satisfied
  --> src/lib.rs:11:9
   |
11 |         ok == forall|i: int| 0 <= i < stock.len() ==> stock[i] > 0,
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ failed this postcondition
...
22 |     true
   |     ---- at the end of the function body
verification results:: 1 verified, 1 errors
```

程式的邏輯正確，驗證仍然失敗。驗證器離開迴圈時，只知道 `n` 已經到底，不知道前面的品項都檢查過了。

#### `03-1-add-invariant`：用不變量說明迴圈的進度

從 `03-0-start` 開始動手：

1. 在 `while` 條件與 `decreases` 之間加上 `invariant`。
2. 第一條寫出 `n` 的範圍。
3. 第二條寫出「前 `n` 個品項都有庫存」。

執行：

```sh
cargo verus verify
```

預期結果：`2 verified, 0 errors`

```text
verification results:: 2 verified, 0 errors
```

<details>
<summary>提示</summary>

第二條和函式的 `ensures` 很像，只是範圍從 `stock.len()` 換成 `n`。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -13,4 +13,7 @@
     let mut n = 0;
     while n < stock.len()
+        invariant
+            n <= stock.len(),
+            forall|i: int| 0 <= i < n ==> stock[i] > 0,
         decreases stock.len() - n,
     {
```

迴圈結束時 `n` 等於 `stock.len()`，「前 `n` 個都有庫存」就等於「全部都有庫存」，正好是函式的規格。結果顯示 2 verified，是因為迴圈和函式本體分開計算。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/03-0-start...03-1-add-invariant)

</details>

### 單元 04：退款規格（約 20 分鐘）

一筆付款可以分次退款，但**累計退款不能超過已付金額**。起點的程式拒絕所有退款，居然也通過驗證。你的任務是補強規格，讓偷懶的實作無法過關，再寫出真正的退款。

#### `04-0-start`：起點，拒絕所有退款也能通過驗證

切換到這一步，再開始這個單元：

```sh
git switch --detach 04-0-start
```

執行：

```sh
cargo verus verify
```

預期結果：`1 verified, 0 errors`

```text
verification results:: 1 verified, 0 errors
```

`refund` 永遠回傳 `false`，仍然通過驗證。規格說「核准的退款不能超過餘額」，卻沒說「符合條件就要核准」。

#### `04-1-full-spec`：把退款規格寫成雙向

從 `04-0-start` 開始動手：

1. 把第一條規格改成雙向：核准的條件，剛好就是金額不超過餘額。
2. 補上核准時、拒絕時，`refunded` 應該變成多少。
3. 補上 `paid` 永遠不變。
4. 不要改函式內容，確認偷懶的實作現在會失敗。

執行：

```sh
cargo verus verify
```

預期結果：`0 verified, 1 errors`（失敗是這一步的正確結果）

```text
error: postcondition not satisfied
  --> src/lib.rs:20:13
   |
20 |               ok == (amount <= old(self).paid - old(self).refunded),
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ failed this postcondition
...
27 | /     {
28 | |         false
29 | |     }
   | |_____- at the end of the function body
verification results:: 0 verified, 1 errors
```

<details>
<summary>提示</summary>

`ok ==> 條件` 是單向，`ok == (條件)` 是雙向。執行前的值寫成 `old(self)`，執行後的值寫成 `final(self)`。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -17,6 +17,12 @@
             old(self).refunded <= old(self).paid,
         ensures
-            // 退款金額不得超過剩餘可退金額。
-            ok ==> amount <= old(self).paid - old(self).refunded,
+            // 核准，若且唯若金額不超過剩餘可退金額。
+            ok == (amount <= old(self).paid - old(self).refunded),
+            // 核准：已退金額增加這次的金額。
+            ok ==> final(self).refunded == old(self).refunded + amount,
+            // 拒絕：已退金額不變。
+            !ok ==> final(self).refunded == old(self).refunded,
+            // 已付金額永遠不變。
+            final(self).paid == old(self).paid,
     {
         false
```

四條規格涵蓋了每一種結果，永遠回傳 `false` 的實作現在會失敗，錯誤指向第一條。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/04-0-start...04-1-full-spec)

</details>

#### `04-2-implement`：實作退款邏輯

從 `04-1-full-spec` 開始動手：

1. 寫出真正的退款：可以退就累加 `refunded` 並回傳 `true`，否則回傳 `false`。
2. 先用最直覺的寫法：已退金額加上這次金額，不超過已付金額就核准。
3. 執行驗證，看看工具提出什麼問題。

執行：

```sh
cargo verus verify
```

預期結果：`0 verified, 1 errors`（失敗是這一步的正確結果）

```text
error: possible arithmetic underflow/overflow
  --> src/lib.rs:28:12
   |
28 |         if self.refunded + amount <= self.paid {
   |            ^^^^^^^^^^^^^^^^^^^^^^
verification results:: 0 verified, 1 errors
```

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -26,5 +26,10 @@
             final(self).paid == old(self).paid,
     {
-        false
+        if self.refunded + amount <= self.paid {
+            self.refunded = self.refunded + amount;
+            true
+        } else {
+            false
+        }
     }
 }
```

邏輯看起來正確，驗證器卻回報 `possible arithmetic underflow/overflow`。`refunded + amount` 可能超過 `u64` 的上限，這時編譯設定不同，程式可能中止，也可能算出很小的數字而誤判為可以退款。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/04-1-full-spec...04-2-implement)

</details>

#### `04-3-fix-overflow`：用減法避開溢位

從 `04-2-implement` 開始動手：

1. 改寫判斷式，讓運算過程不會超過 `u64` 的上限。
2. 重新驗證，直到四條規格都通過。

執行：

```sh
cargo verus verify
```

預期結果：`1 verified, 0 errors`

```text
verification results:: 1 verified, 0 errors
```

<details>
<summary>提示</summary>

前置條件保證 `refunded <= paid`，所以 `paid - refunded` 不會小於 0。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -26,5 +26,5 @@
             final(self).paid == old(self).paid,
     {
-        if self.refunded + amount <= self.paid {
+        if amount <= self.paid - self.refunded {
             self.refunded = self.refunded + amount;
             true
```

前置條件保證 `refunded <= paid`，所以減法不會出錯。通過判斷之後，`refunded + amount` 一定不超過 `paid`，加法也安全了。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/04-2-implement...04-3-fix-overflow)

</details>

**試試看：少寫一條規格，會放過什麼錯誤？**

這個實驗會改壞程式。先把自己的修改 commit，或用 `git stash -u` 收起來，再切換到這一步：

```sh
git switch --detach 04-3-fix-overflow
```

刪掉最後一條規格 `final(self).paid == old(self).paid,`，並在 `self.refunded = self.refunded + amount;` 的下一行加上 `self.paid = 0;`。

```sh
cargo verus verify
```

```text
verification results:: 1 verified, 0 errors
```

每次退款都把已付金額清成 0，驗證仍然通過。沒有寫進規格的資料，就沒有人保護。

做完後執行 `git restore .`，還原這個實驗的修改。這個指令會清除所有還沒 commit 的變更，執行前先用 `git status` 確認。

### 單元 05：用 SPOT 檢查規格（約 15 分鐘）

回到運費函式。這次程式是對的，但規格只寫了「運費是 0 元或 50 元」。**SPOT 是一種小型的證明測試**：寫下一個你確定的答案，看看只靠規格能不能推得出來。

#### `05-0-start`：起點，程式正確但規格太鬆

切換到這一步，再開始這個單元：

```sh
git switch --detach 05-0-start
```

執行：

```sh
cargo verus verify
```

預期結果：`1 verified, 0 errors`

```text
verification results:: 1 verified, 0 errors
```

驗證通過，程式也正確。但這份規格允許 1,000 元的訂單收運費，也允許 10 元的訂單免運。

#### `05-1-add-spot`：用具體答案檢查規格

從 `05-0-start` 開始動手：

1. 在檔案最後新增 `#[cfg(test)] mod spots`，內容放在 `verus!` 裡。
2. 寫一個 `#[test]`：呼叫 `shipping_fee(500)`，再用 `runtime_assert` 確認運費是 0。
3. 加上 `--tests` 執行驗證。

執行：

```sh
cargo verus verify --tests
```

預期結果：`1 verified, 1 errors`（失敗是這一步的正確結果）

```text
error: precondition not satisfied
   --> src/lib.rs:31:9
    |
 31 |         runtime_assert(fee == 0);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^
    |
verification results:: 1 verified, 1 errors
```

<details>
<summary>提示</summary>

SPOT 的註解以 `pdd_spot:` 開頭。需要的 `use` 有三個：`super::*`、`vstd::pervasive::runtime_assert`、`vstd::prelude::*`。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -16,2 +16,20 @@
 
 } // verus!
+
+#[cfg(test)]
+mod spots {
+    use super::*;
+    use vstd::pervasive::runtime_assert;
+    use vstd::prelude::*;
+
+    verus! {
+
+    /// pdd_spot: 剛好 500 元免運。
+    #[test]
+    fn spot_exactly_500_ships_free() {
+        let fee = shipping_fee(500);
+        runtime_assert(fee == 0);
+    }
+
+    } // verus!
+}
```

程式算出來的運費確實是 0，SPOT 仍然失敗，因為驗證器只能使用規格，而規格只說「0 或 50」。失敗的 SPOT 指出規格的漏洞。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/05-0-start...05-1-add-spot)

</details>

#### `05-2-complete-spec`：補齊規格讓 SPOT 通過

從 `05-1-add-spot` 開始動手：

1. 把 `ensures` 換成完整的兩條規則。
2. SPOT 不要修改，重新驗證。

執行：

```sh
cargo verus verify --tests
```

預期結果：`2 verified, 0 errors`

```text
verification results:: 2 verified, 0 errors
```

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -9,6 +9,8 @@
 pub fn shipping_fee(total: u64) -> (fee: u64)
     ensures
-        // 運費只會是 0 元或 50 元。
-        fee == 0 || fee == 50,
+        // 滿 500 元免運。
+        total >= 500 ==> fee == 0,
+        // 未滿 500 元，運費 50 元。
+        total < 500 ==> fee == 50,
 {
     if total >= 500 { 0 } else { 50 }
```

規格補齊之後，驗證器可以從 `500 >= 500` 推出運費是 0，SPOT 就通過了。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/05-1-add-spot...05-2-complete-spec)

</details>

#### `05-3-add-refute`：加上一定要失敗的反向 SPOT

從 `05-2-complete-spec` 開始動手：

1. 再加一個測試，故意寫錯答案：剛好 500 元要收 50 元。
2. 加上 `#[cfg(pdd_refute = "exactly_500_pays")]`，平常不會編譯它。
3. 先確認一般驗證不受影響，再用 `RUSTFLAGS` 打開它，確認驗證器會拒絕。

執行：

```sh
cargo verus verify --tests
RUSTFLAGS='--cfg pdd_refute="exactly_500_pays"' cargo verus verify --tests
```

預期結果：`2 verified, 0 errors`，接著 `2 verified, 1 errors`（失敗是這一步的正確結果）

```text
verification results:: 2 verified, 0 errors

error: precondition not satisfied
   --> src/lib.rs:41:9
    |
 41 |         runtime_assert(fee == 50);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^
    |
verification results:: 2 verified, 1 errors
```

<details>
<summary>提示</summary>

反向 SPOT 的註解以 `pdd_refute:` 開頭。改變 `RUSTFLAGS` 會重新驗證標準函式庫，這一次大約需要 20 秒。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -34,4 +34,12 @@
     }
 
+    /// pdd_refute: 剛好 500 元不該收運費。
+    #[cfg(pdd_refute = "exactly_500_pays")]
+    #[test]
+    fn refute_exactly_500_pays() {
+        let fee = shipping_fee(500);
+        runtime_assert(fee == 50);
+    }
+
     } // verus!
 }
```

一般驗證不受影響。打開反向 SPOT 之後，驗證器拒絕了錯誤答案，這才是正確的結果。如果連錯誤答案都通過，代表規格自相矛盾。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/05-2-complete-spec...05-3-add-refute)

</details>

### 單元 06：突變測試（約 10 分鐘）

SPOT 需要你想出例子，突變測試則由工具代勞：**自動把程式改壞，看看規格抓不抓得到。** 被抓到叫做 killed，沒抓到叫做 survived。

#### `06-0-start`：起點，過鬆的規格放過三個突變

切換到這一步，再開始這個單元：

```sh
git switch --detach 06-0-start
```

執行：

```sh
pdd-kit tool verus mutate --kind code --work /tmp/pdd-mut-weak --out /tmp/pdd-mut-weak.json src/lib.rs
```

預期結果：`3 killed, 3 survived`

```text
MUTATION code: 7 mutants of 7 sites, 3 killed, 3 survived, 1 unviable; score 50% before any equivalent is confirmed.
Survivors (each is a behavior nothing the check ran noticed, or an equivalent mutant):
  src/lib.rs:relational@14:14  src/lib.rs:14
    - if total >= 500 { 0 } else { 50 }
    + if total > 500 { 0 } else { 50 }
  src/lib.rs:constant@14:17.1  src/lib.rs:14
    - if total >= 500 { 0 } else { 50 }
    + if total >= 501 { 0 } else { 50 }
  src/lib.rs:constant@14:17.2  src/lib.rs:14
    - if total >= 500 { 0 } else { 50 }
    + if total >= 499 { 0 } else { 50 }
```

工具做了 7 個改壞的版本：3 個被抓到，3 個存活，另外 1 個改壞了檔案開頭的 `use`，無法檢查，不列入計分。存活的 3 個都改動了 500 元的門檻。這個指令約需 1 到 2 分鐘。重跑時請換一個 `--work` 資料夾名稱。

#### `06-1-complete-spec`：補齊規格，抓到全部突變

從 `06-0-start` 開始動手：

1. 根據存活的突變，找出規格沒有說明的行為。
2. 補齊規格，再執行一次突變測試，直到沒有存活的突變。

執行：

```sh
pdd-kit tool verus mutate --kind code --work /tmp/pdd-mut-full --out /tmp/pdd-mut-full.json src/lib.rs
```

預期結果：`6 killed, 0 survived`

```text
MUTATION code: 7 mutants of 7 sites, 6 killed, 0 survived, 1 unviable; score 100% before any equivalent is confirmed.
```

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -9,6 +9,8 @@
 pub fn shipping_fee(total: u64) -> (fee: u64)
     ensures
-        // 運費只會是 0 元或 50 元。
-        fee == 0 || fee == 50,
+        // 滿 500 元免運。
+        total >= 500 ==> fee == 0,
+        // 未滿 500 元，運費 50 元。
+        total < 500 ==> fee == 50,
 {
     if total >= 500 { 0 } else { 50 }
```

補齊規格之後，6 個可以檢查的突變全部被抓到。請留意，這裡只對程式做突變。PDD Kit 另有 `spec-quality` 工具，合格條件更多，本實驗室沒有執行它，所以這個結果不等於官方的規格品質判定。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/06-0-start...06-1-complete-spec)

</details>

### 單元 07：信任邊界（約 15 分鐘）

折價券金額來自外部服務，看不到內容，也就無法證明。`#[verifier::external_body]` 告訴驗證器：**直接相信它的規格。** 這是一個假設，要寫下理由，也要用測試檢查。

#### `07-0-start`：起點，沒有說明理由的假設

切換到這一步，再開始這個單元：

```sh
git switch --detach 07-0-start
```

執行：

```sh
cargo verus verify
pdd-kit tool verus trust --crate .
```

預期結果：`2 verified, 0 errors`，接著 `1 problem(s)`（失敗是這一步的正確結果）

```text
verification results:: 2 verified, 0 errors

MISSING    external_body shipping::coupon_amount  src/lib.rs:18  (no "// TRUSTED: <why>" in the comments directly above it)
trust account: 1 problem(s): read the lines above
```

驗證通過，trust gate 卻回報 `MISSING`：`coupon_amount` 的承諾沒有經過檢查，也沒有人說明為什麼可以相信它。

#### `07-1-justify`：寫下信任的理由

從 `07-0-start` 開始動手：

1. 在 `#[verifier::external_body]` 的正上方加一行 `// TRUSTED:` 註解。
2. 寫出具體的理由：誰保證、保證什麼、用什麼方式檢查。
3. 再執行一次 trust gate。

執行：

```sh
pdd-kit tool verus trust --crate .
```

預期結果：`trust account: justified`

```text
justified  external_body shipping::coupon_amount  src/lib.rs:19  // TRUSTED: 折價券服務保證單張折抵不超過 1,000 元，由整合測試檢查。
trust account: justified
```

<details>
<summary>提示</summary>

「第三方服務很穩定」不是好理由。好的理由讓審查者知道要去哪裡確認。

</details>

<details>
<summary>參考解答與說明</summary>

`src/lib.rs`：

```diff
@@ -15,4 +15,5 @@
 
 /// 向折價券服務查詢折抵金額。
+// TRUSTED: 折價券服務保證單張折抵不超過 1,000 元，由整合測試檢查。
 #[verifier::external_body]
 pub fn coupon_amount(code: u64) -> (off: u64)
```

trust gate 顯示 `justified`。但註解說「由整合測試檢查」，目前還沒有這個測試。工具不會發現這件事，下一步把它補上。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/07-0-start...07-1-justify)

</details>

#### `07-2-test-assumption`：用整合測試檢查假設

從 `07-1-justify` 開始動手：

1. 新增 `tests/coupon_service.rs`。
2. 呼叫 `coupon_amount`，確認各種代碼的折抵金額都不超過 1,000 元。
3. 執行測試。

執行：

```sh
cargo test
pdd-kit tool verus trust --crate .
```

預期結果：`1 passed; 0 failed`，接著 `trust account: justified`

```text
test coupon_never_exceeds_1000 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

justified  external_body shipping::coupon_amount  src/lib.rs:19  // TRUSTED: 折價券服務保證單張折抵不超過 1,000 元，由整合測試檢查。
trust account: justified
```

<details>
<summary>提示</summary>

整合測試在 crate 外面，要寫 `use shipping::coupon_amount;`。

</details>

<details>
<summary>參考解答與說明</summary>

`tests/coupon_service.rs`（新檔案）：

```rs
//! 檢查折價券服務是否遵守承諾。`coupon_amount` 的 TRUSTED 註解依賴這個測試。
use shipping::coupon_amount;

#[test]
fn coupon_never_exceeds_1000() {
    for code in 0..=10_000 {
        let off = coupon_amount(code);
        assert!(off <= 1000, "代碼 {code} 折抵了 {off} 元");
    }
}
```

測試通過，註解的說法有了依據。實務上，這個測試應該對真正的服務或它的測試環境執行。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/07-1-justify...07-2-test-assumption)

</details>

**試試看：外部服務違反承諾時，誰會發現？**

這個實驗會改壞程式。先把自己的修改 commit，或用 `git stash -u` 收起來，再切換到這一步：

```sh
git switch --detach 07-2-test-assumption
```

把 `coupon_amount` 裡的 `if code == 100 { 100 }` 改成 `if code == 888 { 5000 }`，模擬行銷活動推出 5,000 元的折價券。

```sh
cargo verus verify
pdd-kit tool verus trust --crate .
cargo test
```

```text
verification results:: 2 verified, 0 errors

justified  external_body shipping::coupon_amount  src/lib.rs:19  // TRUSTED: 折價券服務保證單張折抵不超過 1,000 元，由整合測試檢查。
trust account: justified

test coupon_never_exceeds_1000 ... FAILED
thread 'coupon_never_exceeds_1000' panicked at tests/coupon_service.rs:8:9:
代碼 888 折抵了 5000 元
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

驗證通過，trust gate 也通過，只有整合測試失敗。假設一旦不成立，依賴它的證明就失去意義，而證明工具不會提醒你。這就是每個假設都需要測試的原因。

做完後執行 `git restore .`，還原這個實驗的修改。這個指令會清除所有還沒 commit 的變更，執行前先用 `git status` 確認。

### 單元 08：放進 CI（約 15 分鐘）

證明要跟著程式一起維護。這個單元把驗證與 trust gate 放進 GitHub Actions，**之後每次修改都會重新檢查。** 建議先 fork 這個 repo，才能在自己的帳號看到執行結果。

#### `08-1-trust-gate`：產生 CI 使用的 trust gate

從 `07-2-test-assumption` 開始動手：

1. 執行 `pdd-kit tool verus trust-gate`，產生 `.github/pdd-kit/trust-gate.mjs`。
2. 用 `node` 執行它，確認結果和 `pdd-kit tool verus trust` 相同。
3. 把檔案提交到 repo。

執行：

```sh
pdd-kit tool verus trust-gate
node .github/pdd-kit/trust-gate.mjs verus --crate .
```

預期結果：`trust account: justified`

```text
justified  external_body shipping::coupon_amount  src/lib.rs:19  // TRUSTED: 折價券服務保證單張折抵不超過 1,000 元，由整合測試檢查。
trust account: justified
```

<details>
<summary>參考解答與說明</summary>

這個檔案約 800 KB，由工具產生，不需要閱讀，也不要手動修改。升級 PDD Kit 之後要重新產生。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/07-2-test-assumption...08-1-trust-gate)

</details>

#### `08-2-github-actions`：每次修改都重新驗證

從 `08-1-trust-gate` 開始動手：

1. 新增 `.github/workflows/verify.yml`。
2. 依序安裝 PDD Kit、安裝 Verus、執行測試、執行驗證、執行 trust gate。
3. 固定 PDD Kit 的版本，並用 `--check` 確認 trust gate 檔案沒有過期。
4. 推送到自己的 fork，在 Actions 頁面查看結果。

執行：

```sh
pdd-kit tool verus trust-gate --check
```

預期結果：trust gate 檔案是最新版本

```text
./.github/pdd-kit/trust-gate.mjs is the current trust gate for verus.
```

<details>
<summary>提示</summary>

fork 之後，要先到 Actions 頁面啟用 workflow。驗證與 trust gate 之前，都要先執行 `eval "$(pdd-kit tool env)"`。

</details>

<details>
<summary>參考解答與說明</summary>

`.github/workflows/verify.yml`（新檔案）：

```yml
name: 證明檢查

on:
  push:
    branches: [main]
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

env:
  PDD_KIT_VERSION: 0.0.18

jobs:
  verify:
    name: 測試、驗證與 trust gate
    runs-on: ubuntu-24.04
    timeout-minutes: 30
    steps:
      - uses: actions/checkout@v7

      - name: 安裝 PDD Kit
        run: |
          curl -fsSL https://raw.githubusercontent.com/githubnext/pdd-kit/main/scripts/install.sh |
            bash -s -- --version "$PDD_KIT_VERSION" --minimal
          echo "$HOME/.local/bin" >> "$GITHUB_PATH"

      - name: 安裝 Rust 與 Verus
        run: pdd-kit tool verus install

      - name: 執行測試
        run: |
          eval "$(pdd-kit tool env)"
          cargo test

      - name: 驗證規格與 SPOT
        run: |
          eval "$(pdd-kit tool env)"
          cargo verus verify --tests

      - name: 執行 trust gate
        run: |
          eval "$(pdd-kit tool env)"
          node .github/pdd-kit/trust-gate.mjs verus --crate .

      - name: 確認 trust gate 檔案沒有過期
        run: pdd-kit tool verus trust-gate --check
```

CI 執行的指令和你在本機使用的相同。檢查失敗時，PR 會顯示紅燈。要真正擋下合併，還要在 repo 的分支保護規則裡，把這個檢查設為必要條件。

**套用到自己的專案時，記得一併加入 `rust-toolchain.toml`。** GitHub 的執行環境已經有 `rustup`，PDD Kit 偵測到之後會改用系統的 Rust。少了這個檔案，驗證會因為找不到 Rust 1.100.0 而失敗。

[在 GitHub 上比較這一步的全部變更](https://github.com/doggy8088/pdd-kit-lab-rust/compare/08-1-trust-gate...08-2-github-actions)

</details>

## 延伸挑戰

1. 替 `04-3-fix-overflow` 的 `refund` 寫三個 SPOT：全額退款、超額退款、退款後 `paid` 不變。
2. 在 `02-1-fix-checkout` 加入會員規則：會員不論金額都免運。先改規格，看到失敗，再改程式。
3. 對 `04-3-fix-overflow` 執行突變測試，看看有沒有存活的突變。
4. 在自己的 fork 開一個分支，把 `shipping_fee` 的 `>=` 改成 `>`，再開 PR，觀察 CI 在哪一步失敗。
5. 請 AI 代理人完成其中一個步驟，再用 `git diff` 對照參考解答。先看它寫的規格，再看程式。

## 檔案說明

| 路徑 | 內容 |
| --- | --- |
| `src/lib.rs` | 每個步驟主要修改的檔案 |
| `rust-toolchain.toml` | 固定 Rust 的版本，讓已經裝過 `rustup` 的電腦自動下載正確版本 |
| `src/verus_specs.rs` | 集中放置外部規格的模組，本實驗室沒有用到 |
| `tests/coupon_service.rs` | 檢查外部服務假設的整合測試，從 `07-2-test-assumption` 開始出現 |
| `.github/` | trust gate 與 CI 設定，從單元 08 開始出現 |
| `outputs/` | 每個步驟的實際輸出，檔名就是 tag 名稱 |
| `tools/verify-steps.mjs` | 重新驗證每個步驟的腳本 |

## 重新驗證全部步驟

```sh
node tools/verify-steps.mjs
```

腳本會在暫存資料夾裡逐一切換 tag，執行該步驟的指令，再比對結果，不會動到你的檔案。全部執行約需 6 分鐘。只想檢查部分步驟時，加上 tag 開頭的文字，例如 `node tools/verify-steps.mjs 01 02`。

## 疑難排解

**找不到 `pdd-kit`**
把 `~/.local/bin` 加入 `PATH`，再開啟新的終端機。

**找不到 `cargo` 或 `cargo verus`**
目前的終端機還沒有執行 `eval "$(pdd-kit tool env)"`。

**出現 `required rust toolchain 1.100.0 … not found`**
電腦已經有 Rust，但缺少 Verus 需要的版本。請確認目前在 repo 的資料夾裡，或直接執行：

```sh
rustup toolchain install 1.100.0 --profile minimal --component rust-src
```

如果電腦有 `cargo` 卻沒有 `rustup`，例如用 Homebrew 安裝 `rust`，請改用 [rustup](https://rustup.rs) 安裝。

**trust gate 出現 `BUILD ENV` 開頭的問題**
trust gate 也會檢查建置環境。設定了 `LDFLAGS`，或 `PATH` 裡有其他來源的 cargo 外掛，都會被列為問題。改用乾淨的環境執行：

```sh
env -i HOME="$HOME" PATH="$(dirname "$(command -v pdd-kit)"):$(dirname "$(command -v node)"):/usr/bin:/bin" pdd-kit tool verus trust --crate .
```

**Linux 出現 Z3 或 glibc 錯誤**
Verus 使用的 Z3 需要 glibc 2.38 以上，請改用 Ubuntu 24.04、Debian 13 或更新的版本。

**Windows PowerShell 無法執行 `eval`**
用 `pdd-kit tool env --shell powershell` 取得環境變數設定。README 的其他指令以 bash 撰寫，沒有在 Windows 測試過。

**突變測試說資料夾已經存在**
換一個新的 `--work` 資料夾名稱，例如 `/tmp/pdd-mut-weak-2`。這個資料夾必須放在專案外面。

## 測試環境與限制

- 全部步驟在 macOS（Apple 晶片）實測。`main` 另外由 GitHub Actions 在 Ubuntu 24.04 驗證。沒有在 Windows 測試。
- 證明只保證程式符合寫下來的規格，並以標示為 `TRUSTED` 的假設成立為前提。
- 沒有執行 PDD Kit 的 `spec-quality`，突變測試的分數不等於官方的規格品質判定。

## 相關實驗室

- [pdd-kit-lab-typescript](https://github.com/doggy8088/pdd-kit-lab-typescript)：在 TypeScript 裡寫規格，用 LemmaScript 與 Lean 證明。
- [pdd-kit-lab-tla](https://github.com/doggy8088/pdd-kit-lab-tla)：用 TLA+ 找出重複退款，再修正真正的程式。

## 參考資料

- [PDD Kit 官方 repo](https://github.com/githubnext/pdd-kit)
- [Verus 官方教學](https://verus-lang.github.io/verus/guide/)
- [Microsoft Research：用 PDD Kit 驗證全端應用](https://www.microsoft.com/en-us/research/blog/formally-verifying-agent-written-full-stack-web-apps-with-pdd-kit/)
- [Microsoft RiSE：用 SPOT 找出規格缺口](https://risemsr.github.io/blog/2026-04-16-spotting-specs/)
