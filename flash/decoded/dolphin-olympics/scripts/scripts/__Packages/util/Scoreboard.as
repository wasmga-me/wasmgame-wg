class util.Scoreboard
{
   var loader_mc;
   var local_data_so;
   var local_names;
   var local_scores;
   var md;
   var my_scores_btn;
   var param_interval;
   var sb;
   var score_mc;
   var selected;
   var sender_lv;
   var top_scores_btn;
   var i = 0;
   var server = "";
   var loaded = false;
   var loading_global = false;
   var loaded_once = false;
   function Scoreboard(sub_mc, serverPath)
   {
      this.sender_lv = new LoadVars();
      this.server = serverPath;
      this.score_mc = sub_mc;
      this.selected = "global";
      this.md = new util.MathDeluxe();
      this.local_scores = new Array();
      this.local_names = new Array();
      this.loader_mc = this.score_mc.createEmptyMovieClip("loader_mc",this.score_mc.getNextHighestDepth());
      this.local_data_so = SharedObject.getLocal("local_scores");
      this.selected = "local";
      this.selected = "global";
      if(this.local_data_so.data.selected == undefined)
      {
         this.local_data_so.data.selected = this.selected;
      }
      else
      {
         this.selected = this.local_data_so.data.selected;
      }
      this.sortScores();
      this.my_scores_btn = this.score_mc.my_scores_btn;
      this.top_scores_btn = this.score_mc.top_scores_btn;
      this.my_scores_btn.sb = this.top_scores_btn.sb = this;
      this.my_scores_btn.onRelease = function()
      {
         this.sb.hilite(this);
         clearInterval(this.param_interval);
         this.sb.score_mc.gotoAndStop("loading");
         trace("my scores button pressed");
         this.sb.selected = "local";
         this.loading_global = false;
         this.update();
      };
      this.top_scores_btn.onRelease = function()
      {
         this.sb.hilite(this);
         this.sb.score_mc.gotoAndStop("loading");
         trace("top scores button pressed");
         this.sb.selected = "global";
         this.loading_global = false;
         this.update();
      };
   }
   function update()
   {
      if(this.selected == "global")
      {
         this.load_global_scores();
      }
      else if(this.selected == "local")
      {
         this.load_local_scores();
      }
      this.local_data_so.data.selected = this.selected;
   }
   function hilite(mc)
   {
      this.score_mc.hilite_mc._x = mc._x - 27;
   }
   function scoreGainFocus()
   {
      this.score_mc.error_txt.text = "";
   }
   function scoreLoseFocus()
   {
   }
   function sortScores()
   {
      var _loc2_ = this.local_scores;
      _loc2_.sortOn("score",Array.NUMERIC);
      _loc2_.reverse();
      _loc2_ = _loc2_.slice(0,10);
      this.local_scores = _loc2_;
   }
   function addScore(playerName, finalScore, records)
   {
      var _loc2_;
      if(records.length == 5)
      {
         this.sender_lv.highest_jump = this.md.roundTo(records[0].score,2);
         this.sender_lv.longest_jump = this.md.roundTo(records[1].score,2);
         this.sender_lv.biggest_splash = this.md.roundTo(records[2].score,2);
         this.sender_lv.longest_tailslide = this.md.roundTo(records[3].score,2);
         this.sender_lv.highest_speed = this.md.roundTo(records[4].score,2);
         this.local_data_so = SharedObject.getLocal("local_scores");
         _loc2_ = 0;
         while(_loc2_ < records.length)
         {
            if(this.local_data_so.data.records == undefined)
            {
               this.local_data_so.data.records = records;
            }
            else if(this.local_data_so.data.records[_loc2_].score < records[_loc2_].score)
            {
               this.local_data_so.data.records[_loc2_] = records[_loc2_];
            }
            _loc2_ = _loc2_ + 1;
         }
      }
      else
      {
         trace("too many or two few records submitted");
      }
      this.sender_lv.name = playerName;
      this.sender_lv.score = finalScore;
      this.sender_lv.sendAndLoad(this.server + "new_score.php",this.sender_lv,"POST");
      this.local_scores.push({name:playerName,score:finalScore});
      this.sortScores();
      this.local_data_so.data.scores = this.local_scores;
      this.local_data_so.flush();
   }
   function load_local_scores()
   {
      clearInterval(this.param_interval);
      this.loaded = false;
      this.loading_global = false;
      var _loc3_ = this.score_mc;
      _loc3_.title_txt.text = "My Scores";
      this.score_mc.gotoAndStop(1);
      this.local_data_so = SharedObject.getLocal("local_scores");
      if(this.local_data_so.data.scores == undefined)
      {
         this.local_data_so.data.scores = this.local_scores;
      }
      else
      {
         this.local_scores = this.local_data_so.data.scores;
      }
      var _loc2_ = 0;
      while(_loc2_ < 10)
      {
         if(this.local_scores[_loc2_].name != undefined)
         {
            _loc3_["name" + (_loc2_ + 1) + "_txt"].text = this.local_scores[_loc2_].name;
            _loc3_["score" + (_loc2_ + 1) + "_txt"].text = this.local_scores[_loc2_].score;
         }
         else
         {
            _loc3_["name" + (_loc2_ + 1) + "_txt"].text = "-";
            _loc3_["score" + (_loc2_ + 1) + "_txt"].text = "-";
         }
         _loc2_ = _loc2_ + 1;
      }
      var _loc4_;
      if(this.local_data_so.data.records != undefined)
      {
         _loc4_ = this.local_data_so.data.records;
         _loc2_ = 0;
         while(_loc2_ < _loc4_.length)
         {
            if(_loc4_[_loc2_].name != undefined)
            {
               _loc3_["record" + (_loc2_ + 1) + "_name_txt"].text = _loc4_[_loc2_].name;
               _loc3_["record" + (_loc2_ + 1) + "_score_txt"].text = this.md.roundTo(_loc4_[_loc2_].score,2);
            }
            else
            {
               _loc3_["record" + (_loc2_ + 1) + "_name_txt"].text = "-";
               _loc3_["record" + (_loc2_ + 1) + "_score_txt"].text = "0";
            }
            _loc2_ = _loc2_ + 1;
         }
         _loc3_.record1_score_txt.text += " m";
         _loc3_.record2_score_txt.text += " m";
         _loc3_.record3_score_txt.text += " litres";
         _loc3_.record4_score_txt.text += " m";
         _loc3_.record5_score_txt.text += " m/s";
      }
   }
   function add_records(records)
   {
   }
   function load_global_scores()
   {
      var _loc3_;
      var _loc2_;
      if(!this.loading_global)
      {
         _loc3_ = this.score_mc;
         _loc3_.title_txt.text = "Top Scores";
         _loc2_ = this.loader_mc;
         loadVariables(this.server + "get_score.php?flash=1",_loc2_);
         clearInterval(this.param_interval);
         this.checkParamsLoaded();
         this.param_interval = setInterval(this,"checkParamsLoaded",500);
         this.loading_global = true;
      }
   }
   function checkParamsLoaded()
   {
      trace("checking global scores...");
      var _loc3_ = this.score_mc;
      var _loc4_ = this.loader_mc;
      var _loc2_;
      var _loc5_;
      if(_loc4_.name1 == undefined || _loc4_.hs_name == undefined)
      {
         trace("no vars");
      }
      else if(!this.loaded)
      {
         _loc3_.gotoAndStop(1);
         _loc2_ = 1;
         while(_loc2_ < 11)
         {
            if(_loc4_["name" + _loc2_] != undefined && !isNaN(_loc4_["score" + _loc2_]))
            {
               _loc3_["name" + _loc2_ + "_txt"].text = _loc4_["name" + _loc2_];
               _loc3_["score" + _loc2_ + "_txt"].text = _loc4_["score" + _loc2_];
            }
            else
            {
               _loc3_["name" + _loc2_ + "_txt"].text = "-";
               _loc3_["score" + _loc2_ + "_txt"].text = "-";
            }
            _loc2_ = _loc2_ + 1;
         }
         _loc5_ = _loc4_;
         if(!isNaN(_loc5_.lj_score))
         {
            _loc3_.record1_score_txt.text = this.md.roundTo(_loc5_.lj_score,2) + " m";
            _loc3_.record2_score_txt.text = this.md.roundTo(_loc5_.hj_score,2) + " m";
            _loc3_.record3_score_txt.text = this.md.roundTo(_loc5_.bs_score,2) + " litres";
            _loc3_.record4_score_txt.text = this.md.roundTo(_loc5_.ltail_score,2) + " m";
            _loc3_.record5_score_txt.text = this.md.roundTo(_loc5_.hs_score,2) + " m/s";
            _loc3_.record1_name_txt.text = _loc5_.hj_name;
            _loc3_.record2_name_txt.text = _loc5_.lj_name;
            _loc3_.record3_name_txt.text = _loc5_.bs_name;
            _loc3_.record4_name_txt.text = _loc5_.ltail_name;
            _loc3_.record5_name_txt.text = _loc5_.hs_name;
         }
         _loc4_.clear();
         this.loaded = true;
         this.loading_global = false;
         clearInterval(this.param_interval);
      }
      else
      {
         clearInterval(this.param_interval);
         this.loaded = false;
         this.loading_global = false;
      }
   }
   function stopLoading()
   {
      clearInterval(this.param_interval);
   }
   function showScores()
   {
   }
   function hideScores()
   {
   }
}
