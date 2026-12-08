if(_root.percentLoaded == 100)
{
   if(domain != "armorgames.com" && domain != "beta.armorgames.com")
   {
      _root.gotoAndStop("armorBlock");
   }
   else
   {
      gotoAndPlay(3);
   }
}
else
{
   gotoAndPlay(1);
}
