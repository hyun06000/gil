```yaml
new: [{kind: memory, form: when, when: 'a file is saved for the user to open in another app such as Excel', text: 'open the saved file in that app before calling the result done, since reading it back as text can look right while the app shows it wrong', source: {reflected_in: this}}]
```

reason: BOM 요구는 사용자가 다음 Cycle에서 정할 충돌이라 memory:M3을 `by: this`로 promote하면 확인되지 않은 규칙을 확인된 것처럼 기록하게 되므로 건드리지 않았다. 대신 대상 앱에서 직접 열어 확인하라는 교훈만 `when` 규칙으로 남겼다.
