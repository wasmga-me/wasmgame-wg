function __rankz_send__(par1, par2, par3, par4)
{
   par227 = new LoadVars();
   par228 = new LoadVars();
   par227.flashkey = par2;
   par227.SU0249 = par1;
   par227.bmFtZTE = par3;
   par227.c2NvcmUx = par4 + "Z";
   par227.c2NvcmUx = par227.c2NvcmUx.split("0").join("U");
   par227.c2NvcmUx = par227.c2NvcmUx.split("").join("A");
   par227.c2NvcmUx = par227.c2NvcmUx.split("AU").join("Y");
   par227.c2NvcmUx = par227.c2NvcmUx.split("A1").join("B");
   par227.c2NvcmUx = par227.c2NvcmUx.split(".").join("N");
   par227.flashkey = par227.flashkey.split("=").join("");
   par227.SU0249 = par227.SU0249.split("=").join("");
   par228.onLoad = function(success)
   {
      if(success)
      {
         trace(par228.msg);
      }
      else
      {
         trace(par228.loaded);
      }
   };
   par227.sendAndLoad("http://rankz.armorbot.com/submit/as3_v0.php",par228,"POST");
}
displayText = Math.round(_root.timer * 10 / 25) / 10 + " SECONDS";
