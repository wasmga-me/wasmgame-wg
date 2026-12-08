on(release){
   if(spendable >= 5000)
   {
      spendable -= 5000;
      temple = 1;
      temple_._visible = 0;
      temple__._visible = 1;
      SFXpurchase.gotoAndPlay(2);
   }
}
