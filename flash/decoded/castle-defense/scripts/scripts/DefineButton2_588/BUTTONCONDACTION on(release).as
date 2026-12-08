on(release){
   if(spendable >= 15000)
   {
      spendable -= 15000;
      demolitionlab = 1;
      demolitionlab_._visible = 0;
      demolitionlab__._visible = 1;
      SFXpurchase.gotoAndPlay(2);
   }
}
