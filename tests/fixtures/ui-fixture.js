// In-memory test backend only. This entry never ships in the production bundle.
const initialWorkspaces=[{id:'alpha',name:'Dev Project Alpha',path:'/fixture/projects/alpha',runtime:{tool_profile:'compact',permission_mode:'safe',inherit_global_execution_policy:true,history_recording:true,history_context_sessions:[]}},{id:'beta',name:'Very Long Project Name Beta for Continuous Iteration Workspace',path:'/fixture/projects/a-very-long-path/beta',runtime:{tool_profile:'compact',permission_mode:'safe',inherit_global_execution_policy:true,history_recording:true,history_context_sessions:[]}}];
let workspaces=structuredClone(initialWorkspaces);
let runtime={authType:'bearer',mcpServerName:'',permissionMode:'safe',allowedCommands:'git,cargo',executablePaths:'',aiInstructions:'',instructionSources:[],skillSources:[],customInstructionPaths:'',customSkillPaths:'',allowLanAccess:false,allowLocalNoauth:true,restoreRuntimeStateOnLaunch:false,migrationNotice:''};
let proxy={mode:'none',url:''};let gateway={enabled:false,localPort:28765,tunnelType:'none',publicUrl:'',cloudflareMode:'quick',cloudflareHttp2:true,frpProfileId:'',frpServer:'',frpSubdomain:'',frpServerPort:7000,frpTls:false,useProxy:true};let download={githubMirror:'',proxyMode:'system',proxyUrl:''};let failSave=false;let calls=[];let callback=0;
const history={context_revision:'fixture',history_count:1,sessions:[{number:1,path:'/fixture/history/1.md',title:'Develop Page Layout',session_key:'fixture-session',created_at:'2026-10-07T00:00:00Z',updated_at:'2026-10-07T01:00:00Z',bytes:100,entry_count:2,latest_focus:'Complete navigation and prepare review',key_files:['src/router.ts'],snippets:[{turn_id:'1',timestamp:'2026-10-07T01:00:00Z',text:'Completed core navigation while keeping legacy settings route compatibility.'}]}]};
const reviews=[{id:'snapshot',scope:'operation',createdAt:1791331200,summary:'Frozen snapshot of navigation changes',files:1,additions:10,deletions:3,sessionId:'fixture-session'}];
const output=document.getElementById('fixture-result');
document.getElementById('fail-save').onclick=()=>{failSave=true;output.textContent='Next save will fail';};document.getElementById('empty').onclick=()=>{sessionStorage.setItem('fixture-empty','1');location.reload();};document.getElementById('reset').onclick=()=>{sessionStorage.removeItem('fixture-empty');location.reload();};if(sessionStorage.getItem('fixture-empty'))workspaces=[];
const overview=()=>({state:'stopped',localEndpoint:'http://127.0.0.1:28765/mcp',publicEndpoint:'',workspaceCount:workspaces.length,sessionCount:0,registryRevision:1,sessions:[]});
async function invoke(cmd,args={}){
 calls.push({cmd,args});
 if(cmd.startsWith('plugin:'))return cmd.includes('is_minimized')?false:1;
 if((cmd.startsWith('set_')||cmd.startsWith('save_')||cmd==='update_workspace')&&failSave){failSave=false;throw new Error('Test save failed: draft should be preserved.');}
 if(cmd==='list_workspaces')return structuredClone(workspaces);
 if(['restore_runtime_state','set_last_workspace'].includes(cmd))return;
 if(['get_runtime_status','get_global_mcp_overview'].includes(cmd))return overview();
 if(cmd==='get_workspace_git_summary')return {available:true,branch:'feat/clean-code-hardening',changedFiles:3,ahead:1,behind:0,lastCommit:'92ed1a3 · feat(frontend): add Hubs page and polish dashboard/incidents UI',subRepositories:[]};
 if(['create_workspace_review_url','create_session_review_url'].includes(cmd)){const scope=cmd.includes('session')?'session':'workspace';const review={id:scope+'-snapshot',scope,createdAt:1791331200,summary:scope==='session'?'Session-scope frozen snapshot':'Workspace-scope frozen snapshot',files:1,additions:10,deletions:3,sessionId:scope==='session'?args.sessionId:null};if(!reviews.some(item=>item.id===review.id))reviews.push(review);return {reviewId:review.id,url:'http://fixture.invalid/review/'+review.id};}
 if(cmd==='issue_workspace_review_url')return 'http://fixture.invalid/review/'+args.reviewId;
 if(cmd==='open_url'){output.textContent='Open frozen snapshot: '+args.url;return;}
 if(cmd==='detect_installed_ides')return [];
 if(cmd==='list_workspace_reviews')return structuredClone(reviews);
 if(cmd==='list_history_sessions')return history;
 if(cmd==='get_service_usage_stats')return [{service:'mcp',workspaceId:args.id,estimatedTokens:1200,estimatedInputTokens:800,estimatedOutputTokens:400,estimatedToolCallTokens:600,requestCount:12,toolCallCount:8,errorCount:1,inputBytes:3200,outputBytes:1600}];
 if(cmd==='check_global_gateway_health')return [{label:'Local Endpoint',ok:false,detail:'Service is stopped; connection Unchecked.'}];
 if(cmd==='get_upstream_mcp_overview')return {enabled:true,alwaysExposeProxyTools:false,builtinToolCount:28,directExposedToolCount:0,proxyMetaToolCount:0,totalExposedToolCount:28,directToolsWarningThreshold:40,servers:[]};
 if(cmd==='list_upstream_mcp_takeover_backups')return [];
 if(cmd==='get_global_gateway_config')return structuredClone(gateway);
 if(cmd==='get_global_gateway_status')return {state:'running',localUrl:'http://127.0.0.1:'+gateway.localPort+'/mcp',publicUrl:gateway.publicUrl||'',detail:'Local MCP running'};
 if(cmd==='get_gemini_local_bridge_status'||cmd==='prepare_gemini_local_bridge')return {command:'coding-tools-mcp mcp-stdio',binaryPath:'/Applications/Coding Tools MCP.app/Contents/MacOS/coding-tools-mcp-desktop',binaryReady:true,authFilePath:'~/.coding-tools-mcp/stdio-auth.json',credentialsReady:true,authType:runtime.authType,endpoint:'http://127.0.0.1:'+gateway.localPort+'/mcp',issue:''};
 if(cmd==='set_global_gateway_config'){gateway=structuredClone(args.config);return;}
 if(cmd==='get_global_runtime_settings')return structuredClone(runtime);
 if(cmd==='set_global_runtime_settings'){runtime=structuredClone(args.runtime);return;}
 if(cmd==='get_proxy')return structuredClone(proxy);
 if(cmd==='set_proxy'){proxy=structuredClone(args.proxy);return;}
 if(cmd==='list_frp_profiles')return [];
 if(cmd==='get_shared_secret')return 'fixture-secret';
 if(cmd==='get_download_config')return structuredClone(download);
 if(cmd==='set_download_config'){download=structuredClone(args.config);return;}
 if(cmd==='list_software')return [];
 if(cmd==='get_workspace_activity_metrics')return {events:[],totalOperations:2,totalFiles:3,totalAdditions:10,totalDeletions:3};
 if(cmd==='list_tool_audit_records')return {records:[{timestampMs:1791331200000,durationMs:180,requestId:'fixture-request',sessionId:'fixture-session',workspaceId:'alpha',toolName:'apply_patch',wrapperToolName:null,authMethod:'shared_bearer',clientId:'fixture',outcome:'success',errorCategory:null,requestBytes:100,responseBytes:80,changeId:'snapshot',changedFileCount:1}],total:1,errorCount:0,workspaceCount:1,offset:0,limit:50,retentionDays:30,healthMessage:null};
 if(cmd==='scan_global_agent_context')return {sources:[],detectedInstructionSources:[],detectedSkillSources:[]};
 if(cmd==='scan_agent_context')return {instructions:[],skills:[],detectedInstructionSources:[],detectedSkillSources:[]};
 if(cmd==='get_webview_memory_sample')return {supported:false,webviewMb:0};
 if(cmd==='read_workspace_logs')return [{name:'fixture.log',content:'Test environment connection timed out. This log is for UI verification only.'}];
 if(cmd==='update_workspace'){const next=args.profile??args.workspace;workspaces=workspaces.map(w=>w.id===next.id?next:w);return;}
 if(cmd==='check_app_update')return {currentVersion:'0.3.10',latestVersion:'0.3.10',updateAvailable:false};
 throw new Error('Unconfigured test command: '+cmd);
}
window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:()=>{}};
window.__TAURI_INTERNALS__={invoke,metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>++callback,unregisterCallback:()=>{},convertFileSrc:path=>path};
await import('/src/main.ts');
