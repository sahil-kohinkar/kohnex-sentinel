CREATE TABLE IF NOT EXISTS mitre_attack_ttps (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tactic VARCHAR(100) NOT NULL,
    technique_name VARCHAR(255) NOT NULL,
    technique_id VARCHAR(20) NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT '',
    url VARCHAR(512),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS mitre_mappings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    mitre_id UUID NOT NULL REFERENCES mitre_attack_ttps(id) ON DELETE CASCADE,
    entity_id UUID REFERENCES entities(id) ON DELETE CASCADE,
    campaign_id UUID REFERENCES campaigns(id) ON DELETE CASCADE,
    confidence FLOAT NOT NULL DEFAULT 0.5,
    source VARCHAR(100) NOT NULL DEFAULT 'manual',
    mapped_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT at_least_one_target CHECK (
        entity_id IS NOT NULL OR campaign_id IS NOT NULL
    )
);

CREATE INDEX IF NOT EXISTS idx_mitre_mappings_entity ON mitre_mappings(entity_id);
CREATE INDEX IF NOT EXISTS idx_mitre_mappings_campaign ON mitre_mappings(campaign_id);
CREATE INDEX IF NOT EXISTS idx_mitre_mappings_mitre ON mitre_mappings(mitre_id);

INSERT INTO mitre_attack_ttps (tactic, technique_name, technique_id, description) VALUES
('Reconnaissance', 'Active Scanning', 'T1595', 'Adversaries execute active reconnaissance scans to gather information'),
('Reconnaissance', 'Gather Victim Identity Information', 'T1589', 'Collecting victim identifying information such as email addresses'),
('Reconnaissance', 'Search Open Websites/Domains', 'T1593', 'Searching public data sources for victim information'),
('Resource Development', 'Acquire Infrastructure', 'T1583', 'Acquiring infrastructure like domains, servers, or certificates'),
('Initial Access', 'Drive-by Compromise', 'T1189', 'Compromising a system through a web browser visit'),
('Initial Access', 'Exploit Public-Facing Application', 'T1190', 'Exploiting software vulnerabilities in internet-facing systems'),
('Initial Access', 'External Remote Services', 'T1133', 'Using external remote services like VPN or RDP for access'),
('Initial Access', 'Phishing', 'T1566', 'Using phishing messages to gain access to victim systems'),
('Initial Access', 'Valid Accounts', 'T1078', 'Using compromised credentials to access systems'),
('Execution', 'Command and Scripting Interpreter', 'T1059', 'Abusing command and script interpreters for code execution'),
('Execution', 'User Execution', 'T1204', 'Reliance on user action to execute malicious code'),
('Persistence', 'Account Manipulation', 'T1098', 'Manipulating accounts for persistence'),
('Persistence', 'Create Account', 'T1136', 'Creating accounts to maintain access'),
('Persistence', 'Web Shell', 'T1505.003', 'Placing web shells on servers for persistent access'),
('Privilege Escalation', 'Abuse Elevation Control Mechanism', 'T1548', 'Exploiting mechanisms like sudo or UAC for elevation'),
('Privilege Escalation', 'Exploitation for Privilege Escalation', 'T1068', 'Exploiting vulnerabilities to gain higher privileges'),
('Defense Evasion', 'Deobfuscate/Decode Files or Information', 'T1140', 'Deobfuscating or decoding malicious content'),
('Defense Evasion', 'Modify Registry', 'T1112', 'Modifying the Windows registry to evade defenses'),
('Defense Evasion', 'Obfuscated Files or Information', 'T1027', 'Using obfuscation to hide malicious content'),
('Defense Evasion', 'Use Alternate Authentication Material', 'T1550', 'Using alternative credentials like pass-the-hash'),
('Credential Access', 'Brute Force', 'T1110', 'Brute-force attacks on credentials'),
('Credential Access', 'Credentials from Password Stores', 'T1555', 'Extracting credentials from password managers or stores'),
('Credential Access', 'Input Capture', 'T1056', 'Capturing user input such as keystrokes or credentials'),
('Credential Access', 'OS Credential Dumping', 'T1003', 'Dumping credentials from the operating system'),
('Discovery', 'Account Discovery', 'T1087', 'Discovering accounts on a system or domain'),
('Discovery', 'File and Directory Discovery', 'T1083', 'Enumerating files and directories on a system'),
('Discovery', 'Network Service Discovery', 'T1046', 'Scanning for network services running on systems'),
('Discovery', 'Permission Groups Discovery', 'T1069', 'Discovering permission group memberships'),
('Discovery', 'System Information Discovery', 'T1082', 'Gathering system information'),
('Discovery', 'System Network Configuration Discovery', 'T1016', 'Gathering network configuration details'),
('Lateral Movement', 'Exploitation of Remote Services', 'T1210', 'Exploiting remote services for lateral movement'),
('Lateral Movement', 'Remote Services', 'T1021', 'Using legitimate remote services for lateral movement'),
('Lateral Movement', 'Lateral Tool Transfer', 'T1570', 'Transferring tools between compromised systems'),
('Collection', 'Data from Local System', 'T1005', 'Collecting data from the local system'),
('Collection', 'Email Collection', 'T1114', 'Collecting emails from mail servers'),
('Collection', 'Screen Capture', 'T1113', 'Capturing screenshots from compromised systems'),
('Command and Control', 'Application Layer Protocol', 'T1071', 'Using application layer protocols like HTTP/DNS for C2'),
('Command and Control', 'Dynamic Resolution', 'T1568', 'Using DNS or other dynamic resolution for C2'),
('Command and Control', 'Encrypted Channel', 'T1573', 'Using encryption for C2 communication'),
('Command and Control', 'Non-Standard Port', 'T1571', 'Using non-standard ports for C2'),
('Exfiltration', 'Exfiltration Over C2 Channel', 'T1041', 'Exfiltrating data over the existing C2 channel'),
('Exfiltration', 'Exfiltration Over Web Service', 'T1567', 'Exfiltrating data via web services like cloud storage'),
('Exfiltration', 'Data Encrypted for Impact', 'T1486', 'Encrypting data for ransom or impact'),
('Impact', 'Data Destruction', 'T1485', 'Destroying data on target systems'),
('Impact', 'Data Manipulation', 'T1565', 'Manipulating data for impact'),
('Impact', 'Defacement', 'T1491', 'Defacing web pages or internal systems'),
('Impact', 'Endpoint Denial of Service', 'T1499', 'Denying service to endpoint systems'),
('Impact', 'Resource Hijacking', 'T1496', 'Hijacking system resources like compute power for cryptomining')
ON CONFLICT (technique_id) DO NOTHING;
