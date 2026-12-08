on(release){
   if(vDialog)
   {
      return undefined;
   }
   if(_root.vCC != 15)
   {
      SDButton();
      vDialog = true;
      vRestart = false;
      attachMovie("_top","wtop",15000);
   }
}
