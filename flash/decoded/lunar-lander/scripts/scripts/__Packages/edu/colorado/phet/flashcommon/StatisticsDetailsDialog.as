class edu.colorado.phet.flashcommon.StatisticsDetailsDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var common;
   var detailsScroll;
   var okButton;
   var tabHandler;
   var textArea;
   var window;
   function StatisticsDetailsDialog()
   {
      super("statisticsDetails",_level0.common.strings["get"]("PrivacyDetails","Privacy Details"));
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc3_ = "";
      _loc3_ += this.common.strings["get"]("SentInformation","The information shown below will be sent to PhET when the simulation starts.") + "\n\n";
      _loc3_ += "<font size=\"12\">";
      _loc3_ += this.common.statistics.sessionStartMessage(true);
      _loc3_ += "</font>";
      this.textArea = new org.aswing.JTextArea(_loc3_,0,40);
      this.textArea.setHtml(true);
      this.textArea.setEditable(false);
      this.textArea.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      this.textArea.setWordWrap(true);
      this.textArea.setWidth(300);
      this.textArea.setBackground(this.common.backgroundColor);
      this.textArea.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)));
      this.detailsScroll = new org.aswing.JScrollPane(this.textArea,org.aswing.JScrollPane.SCROLLBAR_AS_NEEDED,org.aswing.JScrollPane.SCROLLBAR_AS_NEEDED);
      this.detailsScroll.setPreferredSize(400,300);
      this.detailsScroll.setBorder(new org.aswing.border.EmptyBorder(new org.aswing.border.LineBorder(null,org.aswing.ASColor.GRAY,1,0),new org.aswing.Insets(5,5,5,5)));
      this.window.getContentPane().append(this.detailsScroll);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc4_ = new org.aswing.JPanel(new org.aswing.BoxLayout());
      this.okButton = new org.aswing.JButton(this.common.strings["get"]("OK","OK"));
      this.okButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.okClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.okButton,_loc4_);
      this.window.getContentPane().append(_loc4_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      this.displayMe();
   }
   function setupTabHandler()
   {
      var _loc2_ = new edu.colorado.phet.flashcommon.TabEntry(this.textArea.trigger_mc,edu.colorado.phet.flashcommon.TabHandler.HIGHLIGHT_LOCAL,this.detailsScroll.getVerticalScrollBar().target_mc);
      this.tabHandler.addEntry(_loc2_);
      this.tabHandler.registerKey(this.textArea.trigger_mc,34,function()
      {
         _level0.statisticsDetailsDialog.scroll(10);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,33,function()
      {
         _level0.statisticsDetailsDialog.scroll(-10);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,38,function()
      {
         _level0.statisticsDetailsDialog.scroll(-2);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,40,function()
      {
         _level0.statisticsDetailsDialog.scroll(2);
      }
      );
      this.tabHandler.addAsWingButton(this.okButton);
   }
   function scroll(amount)
   {
      var _loc2_ = this.detailsScroll.getViewport();
      _loc2_.setViewPosition(_loc2_.getViewPosition().move(0,amount));
   }
   function okClicked(src)
   {
      this.manualClose();
   }
}
