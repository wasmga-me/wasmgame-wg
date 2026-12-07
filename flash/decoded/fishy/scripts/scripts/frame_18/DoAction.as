loadVarsText = new loadVars();
loadVarsText.load("http://www.xgenstudios.com/fishy/hst.dat");
loadVarsText.onLoad = function(success)
{
   if(success)
   {
      hstext.text = this.hs;
   }
};
