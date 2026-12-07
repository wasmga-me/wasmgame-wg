on(release){
   trace("!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!");
   var s;
   _parent.SDButton();
   s = new String(lb.E);
   if(s.length == 0)
   {
      lb.E = "Anonimus";
   }
   delete s;
   lb.NameAdd();
   _parent.vRestart = true;
   _parent.TopAdd(lb.E,_parent.vSC + _parent.vBonus);
   _parent.vDialog = true;
   _root.attachMovie("_top","wtop",15000);
   trace("========================================================================================");
}
