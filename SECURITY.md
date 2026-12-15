# Security

Experimental research software, not suitable for untrusted production scripts. The CLI intentionally reads a user-selected file; scripts cannot access host filesystem, network or processes. Input, token and nesting limits reduce resource use but do not constitute OS isolation. No native extensions yet.

Future host APIs must default deny and use explicit permissions, path containment, resource quotas and OS isolation. Avoid sharing sensitive information in public issues. License and brand review remain open; no publication of packages is authorized by this branch.
