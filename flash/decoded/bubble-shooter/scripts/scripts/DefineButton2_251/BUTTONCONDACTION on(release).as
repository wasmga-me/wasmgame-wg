on(release){
   if(vDialog)
   {
      return undefined;
   }
   SDButton();
   vDialog = true;
   vRestart = false;
   attachMovie("_help","whelp",15000);
   whelp._x = (800 - whelp._width) / 2;
   whelp._y = (600 - whelp._height) / 2;
}
