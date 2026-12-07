stop();
this.swapDepths(500);
isLoaded = false;
scoreGrid.sortableColumns = false;
alertGen = function(atext)
{
   mx.controls.Alert.show(atext,"Kitten Cannon",mx.controls.Alert.OK,_parent,alertHandler);
};
scoreGrid.setStyle("themeColor","haloBlue");
setWidths = function()
{
   scoreGrid.getColumnAt(0).width = 50;
   scoreGrid.getColumnAt(1).width = scoreGrid._width - 170;
   scoreGrid.getColumnAt(2).width = 100;
};
loadScores = function(name, score)
{
   isLoaded = false;
   scoreGrid.removeAllColumns();
   scoreGrid.dataProvider = new Array({Rank:"",Name:"Loading... Please wait.",Score:""});
   setWidths();
   load_lv = new LoadVars();
   send_lv = new LoadVars();
   if(name != null && score != null && _root.allowHighScore())
   {
      send_lv.kcname = name;
      send_lv.kcenc = MD5.hex_md5(MD5.hex_md5(score.toString()) + "_bf");
      send_lv.kcscore = score;
   }
   send_lv.sendAndLoad("http://flash.danfleming.net/kittencannon.php",load_lv,"POST");
   load_lv.onLoad = function(success)
   {
      isLoaded = true;
      if(success)
      {
         setScores(load_lv);
      }
   };
};
setScores = function(lv)
{
   scoreGrid.removeAllColumns();
   gridData = new Array();
   i = 1;
   while(i <= 30)
   {
      gridData[i - 1] = {Rank:i,Name:lv["n" + i],Score:_root.addCommas(lv["s" + i])};
      i++;
   }
   scoreGrid.dataProvider = gridData;
   setWidths();
   scoreGrid.selectedIndex = 0;
};
loadScores();
