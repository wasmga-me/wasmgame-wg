function DoJSCommand(command, params)
{
   if(doGetURL)
   {
      getURL("javascript:GetURL_DoFSCommand(\'" + command + "\',\'" + params + "\')","");
   }
   else
   {
      fscommand(command,params);
   }
}
MyXML = "bejeweled.xml";
ONLINE = false;
hack = false;
DoJSCommand("SessionReady","<data></data>");
