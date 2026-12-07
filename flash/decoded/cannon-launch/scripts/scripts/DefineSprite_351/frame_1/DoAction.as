stop();
scoreGrid.sortableColumns = false;
scoreGrid.setStyle("themeColor","haloBlue");
setWidths = function()
{
   scoreGrid.getColumnAt(0).width = 50;
   scoreGrid.getColumnAt(1).width = scoreGrid._width - 170;
   scoreGrid.getColumnAt(2).width = 100;
};
loadScores = function()
{
   scoreGrid.removeAllColumns();
   scoreGrid.dataProvider = new Array({Rank:"",Name:"Loading... Please wait",Score:""});
   setWidths();
   lv = new LoadVars();
   lv.load("http://flash.danfleming.net/kittencannon.php");
   lv.onLoad = function(success)
   {
      if(success)
      {
         setScores(lv);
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
      gridData[i - 1] = {Rank:i,Name:lv["n" + i],Score:lv["s" + i]};
      i++;
   }
   scoreGrid.dataProvider = gridData;
   setWidths();
   scoreGrid.selectedIndex = 0;
};
loadScores();
